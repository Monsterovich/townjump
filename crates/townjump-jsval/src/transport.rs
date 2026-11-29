// townjump extension (not in Holesail): the meaning of the `udp` flag and of the `udp` field of the DHT record.
// Related: record.rs (`record_json`), townjump-pipe/src/mux.rs (the stream tag used in `Both` mode).
use crate::value::JsValue;

/// What a server forwards and a client listens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// `udp` is absent or falsy (Holesail TCP).
    Tcp,
    /// `udp` is truthy (Holesail UDP; the string `'false'` is truthy too, as in JS).
    Udp,
    /// `udp` is the string `both` (any case): TCP and UDP on the same port. Every DHT stream starts with one tag
    /// byte that says which of the two it carries; Holesail peers do not understand it.
    Both,
}

impl Transport {
    /// Classifies a flag value or the `udp` field of a record.
    pub fn of(udp: Option<&JsValue>) -> Transport {
        match udp {
            Some(JsValue::String(s)) if s.eq_ignore_ascii_case("both") => Transport::Both,
            Some(v) if v.truthy() => Transport::Udp,
            _ => Transport::Tcp,
        }
    }

    /// The `protocol` string of `info` and `--lookup`: `tcp`, `udp` or `tcp+udp`.
    pub fn label(self) -> &'static str {
        match self {
            Transport::Tcp => "tcp",
            Transport::Udp => "udp",
            Transport::Both => "tcp+udp",
        }
    }

    /// Does this side handle TCP connections.
    pub fn has_tcp(self) -> bool {
        self != Transport::Udp
    }

    /// Does this side handle UDP datagrams.
    pub fn has_udp(self) -> bool {
        self != Transport::Tcp
    }
}

#[cfg(test)]
#[path = "transport_tests.rs"]
mod tests;
