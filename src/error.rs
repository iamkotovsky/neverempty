use core::fmt;

/// The error returned when a non-empty collection is created from an empty one.
///
/// It's `#[non_exhaustive]`, so it can only be created by this crate and may
/// gain fields in a future version without a breaking change. To check for it,
/// match on the type: `Err(EmptyError { .. })`.
///
/// ```
/// use neverempty::{EmptyError, NonEmptySlice};
///
/// let result = <&NonEmptySlice<i32>>::try_from(&[][..]);
/// assert!(matches!(result, Err(EmptyError { .. })));
/// assert_eq!(result.unwrap_err().to_string(), "collection is empty");
/// ```
///
/// ```compile_fail
/// let e = neverempty::EmptyError; // can't be created outside the crate
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct EmptyError;

impl fmt::Display for EmptyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("collection is empty")
    }
}

impl core::error::Error for EmptyError {}
