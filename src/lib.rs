//! Collections that are guaranteed to contain at least one element.
//!
//! - [`NonEmptySlice<T>`]: an unsized slice type, used as `&NonEmptySlice<T>`
//!   just like `&[T]`.
//! - [`NonEmptyVec<T>`]: an owned, growable vector (requires the `alloc`
//!   feature, enabled by default).
//!
//! Both deref to the standard types (`NonEmptyVec<T> → NonEmptySlice<T> → [T]`),
//! so the whole slice API works as usual. Methods whose result is guaranteed by
//! non-emptiness, such as [`first`](NonEmptySlice::first) and
//! [`last`](NonEmptySlice::last), return values instead of `Option`s.
//!
//! Methods with std names return std types (`as_slice` gives `&[T]`, `len` a
//! `usize`), and methods prefixed `ne_` return the non-empty types
//! ([`ne_len`](NonEmptySlice::ne_len), [`ne_iter`](NonEmptySlice::ne_iter),
//! `as_ne_slice`, `into_ne_vec`, ...).
//!
//! ```
//! use neverempty::NonEmptySlice;
//!
//! let s = NonEmptySlice::new(&[3, 1, 2]).unwrap();
//! let max: &i32 = s.iter().max().unwrap(); // from `[T]`
//! let first: &i32 = s.first();             // never `None`
//! assert_eq!((*max, *first), (3, 3));
//! ```
#![cfg_attr(not(test), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "alloc")]
mod boxed;
mod eq;
mod error;
mod iter;
#[cfg(feature = "alloc")]
mod rc;
mod slice;
#[cfg(feature = "alloc")]
mod vec;

pub use error::EmptyError;
pub use iter::{FromNonEmptyIterator, NonEmptyIter};
pub use slice::NonEmptySlice;
#[cfg(feature = "alloc")]
pub use vec::NonEmptyVec;

// Runs the README examples as doctests without rendering the README on docs.rs.
#[cfg(all(doctest, feature = "alloc"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
