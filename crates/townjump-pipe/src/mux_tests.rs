// Tests for the stream tag of `--udp both`: round trip, refusal of untagged Holesail data, end of stream, timeout.
use super::*;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};

#[test]
fn tags_round_trip_and_unknown_bytes_are_refused() {
    for kind in [StreamKind::Tcp, StreamKind::Udp] {
        assert_eq!(StreamKind::from_tag(kind.tag()), Some(kind));
    }
    // A Holesail UDP frame starts with 0x00; TCP protocols with ASCII ('G', 'S') or 0x16 (TLS).
    for byte in [0x00, b'G', b'S', 0x16, 0xff] {
        assert_eq!(StreamKind::from_tag(byte), None, "0x{byte:02x}");
    }
}

#[tokio::test]
async fn the_tag_is_read_and_the_rest_of_the_stream_is_untouched() {
    for kind in [StreamKind::Tcp, StreamKind::Udp] {
        let (mut client, mut server) = duplex(64);
        send_kind(&mut client, kind).await.unwrap();
        client.write_all(b"payload").await.unwrap();
        drop(client);
        assert_eq!(recv_kind(&mut server, TAG_TIMEOUT).await.unwrap(), kind);
        let mut rest = Vec::new();
        server.read_to_end(&mut rest).await.unwrap();
        assert_eq!(rest, b"payload");
    }
}

#[tokio::test]
async fn untagged_data_is_invalid() {
    let (mut client, mut server) = duplex(64);
    client.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
    let err = recv_kind(&mut server, TAG_TIMEOUT).await.unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
}

#[tokio::test]
async fn end_of_stream_before_the_tag_is_an_error() {
    let (client, mut server) = duplex(64);
    drop(client);
    let err = recv_kind(&mut server, TAG_TIMEOUT).await.unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
}

#[tokio::test]
async fn a_silent_peer_times_out() {
    let (_client, mut server) = duplex(64);
    let err = recv_kind(&mut server, Duration::from_millis(20))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::TimedOut);
}
