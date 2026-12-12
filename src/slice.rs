use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::hint::unreachable_unchecked;
use core::num::NonZero;
use core::ops::{Deref, DerefMut};
use core::slice;

use crate::EmptyError;

/// A slice that is guaranteed to contain at least one element.
///
/// Like `[T]`, this is an unsized type and is always used behind a reference:
/// `&NonEmptySlice<T>` or `&mut NonEmptySlice<T>`. It derefs to `[T]`, so the
/// whole slice API is available. Methods whose result is guaranteed by
/// non-emptiness ([`first`], [`last`], [`split_first`], ...) are shadowed by
/// versions that don't return `Option`.
///
/// Naming rule: methods with std names return std types (`as_slice` gives
/// `&[T]`, `len` a `usize`), and `ne_` methods return non-empty types
/// (`ne_len`, `ne_iter`, `to_ne_vec`, ...).
///
/// ```
/// use neverempty::NonEmptySlice;
///
/// let data = [3, 1, 2];
/// let ne = NonEmptySlice::new(&data).unwrap();
///
/// assert_eq!(*ne.first(), 3);           // `&T`, not `Option<&T>`
/// assert_eq!(ne.iter().max(), Some(&3)); // the rest comes from `[T]`
/// assert!(NonEmptySlice::<i32>::new(&[]).is_none());
/// ```
///
/// [`first`]: NonEmptySlice::first
/// [`last`]: NonEmptySlice::last
/// [`split_first`]: NonEmptySlice::split_first
// Invariant: the wrapped slice is never empty. Every `unsafe` block in this
// module relies on it, so the field must stay private.
#[repr(transparent)]
pub struct NonEmptySlice<T>([T]);

impl<T> NonEmptySlice<T> {
    /// Views `slice` as a non-empty slice, or returns `None` if it is empty.
    pub const fn new(slice: &[T]) -> Option<&Self> {
        if slice.is_empty() {
            None
        } else {
            // SAFETY: just checked that the slice is non-empty.
            Some(unsafe { Self::new_unchecked(slice) })
        }
    }

    /// Views `slice` as a mutable non-empty slice, or returns `None` if it
    /// is empty.
    pub const fn new_mut(slice: &mut [T]) -> Option<&mut Self> {
        if slice.is_empty() {
            None
        } else {
            // SAFETY: just checked that the slice is non-empty.
            Some(unsafe { Self::new_mut_unchecked(slice) })
        }
    }

    /// Views `slice` as a non-empty slice without checking.
    ///
    /// # Safety
    ///
    /// `slice` must not be empty.
    pub const unsafe fn new_unchecked(slice: &[T]) -> &Self {
        debug_assert!(!slice.is_empty());
        // SAFETY: `NonEmptySlice<T>` is `repr(transparent)` over `[T]`, so both
        // have the same layout and the same pointer metadata (the length),
        // which the cast keeps. The caller guarantees the invariant.
        unsafe { &*(slice as *const [T] as *const Self) }
    }

    /// Views `slice` as a mutable non-empty slice without checking.
    ///
    /// # Safety
    ///
    /// `slice` must not be empty.
    pub const unsafe fn new_mut_unchecked(slice: &mut [T]) -> &mut Self {
        debug_assert!(!slice.is_empty());
        // SAFETY: see `new_unchecked`. Handing out `&mut Self` can't break the
        // invariant, because a `&mut [T]` can't change its length.
        unsafe { &mut *(slice as *mut [T] as *mut Self) }
    }

    /// Views a single element as a slice of length 1.
    pub const fn from_ref(value: &T) -> &Self {
        // SAFETY: the slice has exactly one element.
        unsafe { Self::new_unchecked(slice::from_ref(value)) }
    }

    /// Views a single element as a mutable slice of length 1.
    pub const fn from_mut(value: &mut T) -> &mut Self {
        // SAFETY: the slice has exactly one element.
        unsafe { Self::new_mut_unchecked(slice::from_mut(value)) }
    }

    /// Returns the elements as a plain slice.
    pub const fn as_slice(&self) -> &[T] {
        &self.0
    }

    /// Returns the elements as a plain mutable slice. It can change elements
    /// but not the length, so the guarantee is safe.
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.0
    }

    /// Returns the number of elements as a [`NonZero`].
    ///
    /// `len()` comes from `[T]` and returns a plain `usize`, like std. Use
    /// this when the guarantee helps, for example to divide without a
    /// division-by-zero check: `sum / s.ne_len()`.
    pub const fn ne_len(&self) -> NonZero<usize> {
        // SAFETY: the slice is never empty.
        unsafe { NonZero::new_unchecked(self.0.len()) }
    }

    /// Returns the first element. Unlike `[T]::first`, there is no `Option`.
    pub const fn first(&self) -> &T {
        self.split_first().0
    }

    /// Returns the first element mutably, without an `Option`.
    pub const fn first_mut(&mut self) -> &mut T {
        self.split_first_mut().0
    }

    /// Returns the last element. Unlike `[T]::last`, there is no `Option`.
    pub const fn last(&self) -> &T {
        self.split_last().0
    }

    /// Returns the last element mutably, without an `Option`.
    pub const fn last_mut(&mut self) -> &mut T {
        self.split_last_mut().0
    }

    /// Returns the first element and the rest, which may be empty. Unlike
    /// `[T]::split_first`, there is no `Option`.
    pub const fn split_first(&self) -> (&T, &[T]) {
        match &self.0 {
            [first, rest @ ..] => (first, rest),
            // SAFETY: the slice is never empty.
            [] => unsafe { unreachable_unchecked() },
        }
    }

    /// Returns the first element and the rest mutably, without an `Option`.
    pub const fn split_first_mut(&mut self) -> (&mut T, &mut [T]) {
        match &mut self.0 {
            [first, rest @ ..] => (first, rest),
            // SAFETY: the slice is never empty.
            [] => unsafe { unreachable_unchecked() },
        }
    }

    /// Returns the last element and the rest, which may be empty. Unlike
    /// `[T]::split_last`, there is no `Option`.
    pub const fn split_last(&self) -> (&T, &[T]) {
        match &self.0 {
            [rest @ .., last] => (last, rest),
            // SAFETY: the slice is never empty.
            [] => unsafe { unreachable_unchecked() },
        }
    }

    /// Returns the last element and the rest mutably, without an `Option`.
    pub const fn split_last_mut(&mut self) -> (&mut T, &mut [T]) {
        match &mut self.0 {
            [rest @ .., last] => (last, rest),
            // SAFETY: the slice is never empty.
            [] => unsafe { unreachable_unchecked() },
        }
    }
}

impl<T> Deref for NonEmptySlice<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T> DerefMut for NonEmptySlice<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<T> AsRef<[T]> for NonEmptySlice<T> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}

impl<T> AsMut<[T]> for NonEmptySlice<T> {
    fn as_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<'a, T> TryFrom<&'a [T]> for &'a NonEmptySlice<T> {
    type Error = EmptyError;

    fn try_from(slice: &'a [T]) -> Result<Self, EmptyError> {
        NonEmptySlice::new(slice).ok_or(EmptyError)
    }
}

impl<'a, T> TryFrom<&'a mut [T]> for &'a mut NonEmptySlice<T> {
    type Error = EmptyError;

    fn try_from(slice: &'a mut [T]) -> Result<Self, EmptyError> {
        NonEmptySlice::new_mut(slice).ok_or(EmptyError)
    }
}

// `for` loops don't auto-deref, so these are needed for `for x in ne`.
impl<'a, T> IntoIterator for &'a NonEmptySlice<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut NonEmptySlice<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

// The remaining traits delegate to `[T]`, so a `NonEmptySlice` formats,
// compares and hashes exactly like the slice it wraps. `PartialEq` is in
// `eq.rs`.

impl<T: fmt::Debug> fmt::Debug for NonEmptySlice<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: Eq> Eq for NonEmptySlice<T> {}

impl<T: PartialOrd> PartialOrd for NonEmptySlice<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl<T: Ord> Ord for NonEmptySlice<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<T: Hash> Hash for NonEmptySlice<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_empty() {
        assert!(NonEmptySlice::<u8>::new(&[]).is_none());
        assert!(NonEmptySlice::<u8>::new_mut(&mut []).is_none());
        assert_eq!(<&NonEmptySlice<u8>>::try_from(&[][..]), Err(EmptyError));
    }

    #[test]
    fn accessors() {
        let ne = NonEmptySlice::new(&[1, 2, 3]).unwrap();
        assert_eq!(ne.len(), 3);
        assert_eq!(ne.ne_len().get(), 3);
        assert_eq!(6 / ne.ne_len(), 2);
        assert_eq!(*ne.first(), 1);
        assert_eq!(*ne.last(), 3);
        assert_eq!(ne.split_first(), (&1, &[2, 3][..]));
        assert_eq!(ne.split_last(), (&3, &[1, 2][..]));
    }

    #[test]
    fn single_element() {
        let ne = NonEmptySlice::from_ref(&7);
        assert_eq!(ne.first(), ne.last());
        assert_eq!(ne.split_first(), (&7, &[][..]));
    }

    #[test]
    fn mutation_through_deref_mut() {
        let mut data = [3, 1, 2];
        let ne = NonEmptySlice::new_mut(&mut data).unwrap();
        ne.sort();
        *ne.first_mut() += 10;
        *ne.last_mut() += 20;
        for x in &mut *ne {
            *x *= 2;
        }
        assert_eq!(data, [22, 4, 46]);
    }

    #[test]
    fn delegated_traits() {
        let ne = NonEmptySlice::new(&[1, 2]).unwrap();
        assert_eq!(*ne, [1, 2][..]);
        assert_eq!([1, 2][..], *ne);
        assert!(ne < NonEmptySlice::new(&[1, 3]).unwrap());
        assert_eq!(std::format!("{ne:?}"), "[1, 2]");
    }

    #[test]
    fn usable_in_const() {
        const NE: &NonEmptySlice<u8> = match NonEmptySlice::new(&[4, 5]) {
            Some(ne) => ne,
            None => panic!(),
        };
        const FIRST: u8 = *NE.first();
        assert_eq!(FIRST, 4);
    }
}
