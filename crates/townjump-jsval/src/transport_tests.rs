// Tests for `Transport::of` and its labels.
use super::*;

fn text(s: &str) -> JsValue {
    JsValue::String(s.to_owned())
}

#[test]
fn absent_or_falsy_udp_is_tcp() {
    for udp in [
        None,
        Some(JsValue::Null),
        Some(JsValue::Bool(false)),
        Some(JsValue::Number(0.0)),
        Some(text("")),
    ] {
        assert_eq!(Transport::of(udp.as_ref()), Transport::Tcp, "{udp:?}");
    }
}

#[test]
fn truthy_udp_is_udp_including_the_string_false() {
    for udp in [
        JsValue::Bool(true),
        JsValue::Number(1.0),
        text("false"),
        text("yes"),
    ] {
        assert_eq!(Transport::of(Some(&udp)), Transport::Udp, "{udp:?}");
    }
}

#[test]
fn the_string_both_in_any_case_is_both() {
    for udp in ["both", "BOTH", "Both"] {
        assert_eq!(Transport::of(Some(&text(udp))), Transport::Both, "{udp}");
    }
}

#[test]
fn labels_and_halves() {
    assert_eq!(
        [Transport::Tcp, Transport::Udp, Transport::Both].map(Transport::label),
        ["tcp", "udp", "tcp+udp"]
    );
    assert!(Transport::Both.has_tcp() && Transport::Both.has_udp());
    assert!(Transport::Tcp.has_tcp() && !Transport::Tcp.has_udp());
    assert!(!Transport::Udp.has_tcp() && Transport::Udp.has_udp());
}
