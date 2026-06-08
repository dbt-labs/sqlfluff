use std::{fmt::Display, hash::Hash, ops::Range};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Slice {
    pub start: usize,
    pub stop: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_line: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_col: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_byte: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_byte: Option<usize>,
}

impl From<Range<usize>> for Slice {
    fn from(value: Range<usize>) -> Self {
        Self {
            start: value.start,
            stop: value.end,
            start_line: None,
            start_col: None,
            start_byte: None,
            stop_byte: None,
        }
    }
}

impl PartialEq for Slice {
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start && self.stop == other.stop
    }
}

impl Eq for Slice {}

impl Hash for Slice {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.start.hash(state);
        self.stop.hash(state);
    }
}

impl Slice {
    pub fn slice_is_point(test_slice: &Range<usize>) -> bool {
        test_slice.start == test_slice.end
    }

    pub fn len(&self) -> usize {
        self.stop.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.stop
    }

    #[must_use]
    pub fn with_start_position(mut self, line: usize, col: usize) -> Self {
        self.start_line = Some(line);
        self.start_col = Some(col);
        self
    }

    #[must_use]
    pub fn with_byte_slice(mut self, start_byte: usize, stop_byte: usize) -> Self {
        self.start_byte = Some(start_byte);
        self.stop_byte = Some(stop_byte);
        self
    }

    #[must_use]
    pub fn start_position(&self) -> Option<(usize, usize)> {
        Some((self.start_line?, self.start_col?))
    }

    #[must_use]
    pub fn byte_slice(&self) -> Option<(usize, usize)> {
        Some((self.start_byte?, self.stop_byte?))
    }
}

impl Display for Slice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "slice({}, {}, None)", self.start, self.stop)
    }
}
