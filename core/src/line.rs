use std::fmt;

use crate::marker::Marker;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
            self.year, self.month, self.day, self.hour, self.minute, self.second, self.millis
        )
    }
}

pub const DATE_LEN: usize = 10;

pub fn text(at: Stamp, text: &[u16]) -> Vec<u8> {
    format!("{at}\t{}\n", one_line(text)).into_bytes()
}

pub fn marker(at: Stamp, marker: Marker) -> Vec<u8> {
    format!("{at}\t{marker}\n").into_bytes()
}

pub(crate) fn one_line(text: &[u16]) -> String {
    String::from_utf16_lossy(text).chars().map(|c| if c == '\r' || c == '\n' { '\x1f' } else { c }).collect()
}

/// Takes the string: the numeric version wraps builds past 65535.
pub fn dotted_version(file_version: &str) -> String {
    file_version.chars().filter(|c| *c != ' ').map(|c| if c == ',' { '.' } else { c }).collect()
}

#[cfg(test)]
pub(crate) const fn at(day: u16, hour: u16, minute: u16, second: u16, millis: u16) -> Stamp {
    Stamp { year: 2026, month: 10, day, hour, minute, second, millis }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn line_is_stamp_tab_text() {
        let l = text(at(26, 9, 5, 3, 7), &utf16("Berú ✦ Cathan’s"));
        assert_eq!(String::from_utf8(l).unwrap(), "2026-10-26 09:05:03.007\tBerú ✦ Cathan’s\n");
    }

    #[test]
    fn newlines_become_unit_separators() {
        let l = text(at(26, 0, 0, 0, 0), &utf16("a\r\nb\nc\rd"));
        assert_eq!(String::from_utf8(l).unwrap(), "2026-10-26 00:00:00.000\ta\x1f\x1fb\x1fc\x1fd\n");
    }

    #[test]
    fn trailing_no_break_spaces_are_kept() {
        let l = text(at(26, 0, 0, 0, 0), &utf16("ASKARI GREAVES\u{a0}\u{a0}"));
        assert!(String::from_utf8(l).unwrap().ends_with("GREAVES\u{a0}\u{a0}\n"));
    }

    #[test]
    fn unpaired_surrogate_is_replaced_not_dropped() {
        let l = text(at(26, 0, 0, 0, 0), &[0x61, 0xD800, 0x62]);
        assert_eq!(String::from_utf8(l).unwrap(), "2026-10-26 00:00:00.000\ta\u{fffd}b\n");
    }

    #[test]
    fn version_is_dotted() {
        assert_eq!(dotted_version("3, 2, 3, 73883"), "3.2.3.73883");
    }
}
