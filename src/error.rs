use core::fmt;

/// The error returned when a non-empty collection is created from an empty one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EmptyError;

impl fmt::Display for EmptyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("collection is empty")
    }
}

impl core::error::Error for EmptyError {}
