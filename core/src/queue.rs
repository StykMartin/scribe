use crate::line::{self, Stamp};
use crate::marker::Marker;

pub const MAX_PENDING: usize = 32 << 20;

pub struct Queue {
    buf: Vec<u8>,
    in_flight: usize,
    dropped: u64,
    max: usize,
}

impl Queue {
    pub const fn new(max: usize) -> Self {
        Self { buf: Vec::new(), in_flight: 0, dropped: 0, max }
    }

    pub fn push(&mut self, at: Stamp, line: &[u8]) {
        if self.in_flight + self.buf.len() + line.len() > self.max {
            self.dropped += line.len() as u64;
            return;
        }
        if self.dropped > 0 {
            self.buf.extend(line::marker(at, Marker::Dropped(self.dropped)));
            self.dropped = 0;
        }
        self.buf.extend_from_slice(line);
    }

    pub fn take(&mut self) -> Vec<u8> {
        self.in_flight = self.buf.len();
        core::mem::take(&mut self.buf)
    }

    /// Ends a [`take`](Self::take): `rest` is what could not be written.
    pub fn restore(&mut self, mut rest: Vec<u8>) {
        self.in_flight = 0;
        if !rest.is_empty() {
            rest.append(&mut self.buf);
            self.buf = rest;
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::at;

    fn text(q: &mut Queue) -> String {
        String::from_utf8(q.take()).unwrap()
    }

    #[test]
    fn restored_lines_go_before_newer_ones() {
        let mut q = Queue::new(MAX_PENDING);
        q.push(at(26, 0, 0, 0, 0), b"old\n");
        let batch = q.take();
        q.push(at(26, 0, 0, 0, 1), b"new\n");
        q.restore(batch);
        assert_eq!(text(&mut q), "old\nnew\n");
        assert!(q.is_empty());
    }

    #[test]
    fn over_the_limit_new_lines_are_dropped_and_reported_where_they_were() {
        let mut q = Queue::new(8);
        q.push(at(26, 1, 2, 3, 4), b"kept\n");
        q.push(at(26, 1, 2, 3, 5), b"lost\n");
        q.push(at(26, 1, 2, 3, 6), b"lost\n");
        assert_eq!(text(&mut q), "kept\n");
        q.restore(Vec::new());
        q.push(at(26, 1, 2, 3, 7), b"next\n");
        assert_eq!(text(&mut q), "2026-10-26 01:02:03.007\t@@DROPPED 10\nnext\n");
    }

    #[test]
    fn lines_being_written_count_towards_the_limit() {
        let mut q = Queue::new(8);
        q.push(at(26, 1, 2, 3, 4), b"stuck\n");
        let batch = q.take();
        q.push(at(26, 1, 2, 3, 5), b"lost\n");
        assert!(q.is_empty());
        q.restore(batch);
        assert_eq!(text(&mut q), "stuck\n");
    }
}
