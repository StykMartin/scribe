use std::fmt;

use crate::line;

/// Bump with FORMAT.md.
pub const FORMAT_VERSION: u32 = 1;
pub const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, Debug)]
pub enum Marker<'a> {
    Connected,
    Scribe { game: &'a str, pid: u32 },
    Stop,
    Braille(&'a [u16]),
    Dropped(u64),
    Disconnected,
}

impl fmt::Display for Marker<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Connected => write!(f, "@@CONNECTED"),
            Self::Scribe { game, pid } => {
                write!(f, "@@SCRIBE format={FORMAT_VERSION} plugin={PLUGIN_VERSION} game={game} pid={pid}")
            }
            Self::Stop => write!(f, "@@STOP"),
            Self::Braille(text) => write!(f, "@@BRL {}", line::one_line(text)),
            Self::Dropped(bytes) => write!(f, "@@DROPPED {bytes}"),
            Self::Disconnected => write!(f, "@@DISCONNECTED"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_are_the_ones_in_format_md() {
        let text: Vec<u16> = "a\nb".encode_utf16().collect();
        let written = [
            (Marker::Connected, "@@CONNECTED".into()),
            (
                Marker::Scribe { game: "3.2.3.73883", pid: 1832 },
                format!("@@SCRIBE format=1 plugin={PLUGIN_VERSION} game=3.2.3.73883 pid=1832"),
            ),
            (Marker::Stop, "@@STOP".into()),
            (Marker::Braille(&text), "@@BRL a\x1fb".into()),
            (Marker::Dropped(11), "@@DROPPED 11".into()),
            (Marker::Disconnected, "@@DISCONNECTED".into()),
        ];
        for (marker, expected) in &written {
            assert_eq!(marker.to_string(), *expected);
        }

        let name = |s: &str| s.split([' ', '`']).next().unwrap().to_owned();
        let documented: Vec<String> =
            include_str!("../../FORMAT.md").lines().filter_map(|l| l.strip_prefix("| `")).map(name).collect();
        assert_eq!(documented, written.map(|(_, s)| name(&s)));
    }
}
