use std::io;

use crate::line::DATE_LEN;

pub trait Sink {
    fn append(&mut self, day: &str, lines: &[u8]) -> io::Result<()>;
}

/// Returns the bytes written; stops at the first day that fails.
pub fn write(batch: &[u8], sink: &mut impl Sink) -> (usize, io::Result<()>) {
    let lines: Vec<&[u8]> = batch.split_inclusive(|&b| b == b'\n').collect();
    let mut rest = batch;
    for day in lines.chunk_by(|a, b| date(a) == date(b)) {
        let (now, later) = rest.split_at(day.iter().map(|l| l.len()).sum());
        if let Err(e) = sink.append(&String::from_utf8_lossy(date(now)), now) {
            return (batch.len() - rest.len(), Err(e));
        }
        rest = later;
    }
    (batch.len(), Ok(()))
}

fn date(line: &[u8]) -> &[u8] {
    line.get(..DATE_LEN).unwrap_or(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Mem {
        days: BTreeMap<String, String>,
        fail_on: Option<&'static str>,
    }

    impl Sink for Mem {
        fn append(&mut self, day: &str, lines: &[u8]) -> io::Result<()> {
            if self.fail_on == Some(day) {
                return Err(io::ErrorKind::Other.into());
            }
            self.days.entry(day.into()).or_default().push_str(std::str::from_utf8(lines).unwrap());
            Ok(())
        }
    }

    const MIDNIGHT: &[u8] =
        b"2026-10-25 23:59:59.900\tlast\n2026-10-26 00:00:00.100\tfirst\n2026-10-26 00:00:00.200\tsecond\n";

    #[test]
    fn a_batch_across_midnight_splits_by_each_lines_date() {
        let mut m = Mem::default();
        assert_eq!(write(MIDNIGHT, &mut m).0, MIDNIGHT.len());
        assert_eq!(m.days["2026-10-25"], "2026-10-25 23:59:59.900\tlast\n");
        assert_eq!(m.days["2026-10-26"], "2026-10-26 00:00:00.100\tfirst\n2026-10-26 00:00:00.200\tsecond\n");
    }

    #[test]
    fn a_failed_day_stops_the_batch_there() {
        let mut m = Mem { fail_on: Some("2026-10-26"), ..Default::default() };
        let (done, result) = write(MIDNIGHT, &mut m);
        assert!(result.is_err());
        assert_eq!(&MIDNIGHT[done..], b"2026-10-26 00:00:00.100\tfirst\n2026-10-26 00:00:00.200\tsecond\n");
        assert_eq!(m.days.len(), 1);
    }
}
