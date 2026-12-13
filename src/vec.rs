use alloc::borrow::ToOwned;
use alloc::vec::{self, Vec};
use core::borrow::{Borrow, BorrowMut};
use core::fmt;
use core::num::NonZero;
use core::ops::{Deref, DerefMut};
use core::slice;

use crate::{EmptyError, NonEmptySlice};

/// A [`Vec`] that is guaranteed to contain at least one element.
///
/// It derefs to [`NonEmptySlice<T>`], which derefs to `[T]`, so all slice
/// methods are available, with `first`, `last`, `len`, ... returning values
/// instead of `Option`s. Methods that can change the length are reimplemented
/// here with signatures that keep the vector non-empty.
///
/// ```
/// use neverempty::{NonEmptyVec, ne_vec};
///
/// let mut v = ne_vec![1, 2];
/// v.push(3);
/// assert_eq!(*v.last(), 3);
/// assert_eq!(v.pop(), Some(3));
/// assert_eq!(v.pop(), Some(2));
/// assert_eq!(v.pop(), None); // the last element is never removed
/// assert_eq!(*v.first(), 1);
/// ```
// Invariant: the inner `Vec` is never empty. `as_ne_slice` relies on it with
// `unsafe`, so every method that can shrink the vector is part of the safety
// boundary. The field must stay private and the inner `Vec` must never be
// handed out mutably.
//
// `PartialEq` is implemented in `eq.rs`, generically over the element type,
// which a derive can't do.
#[derive(Clone, Eq, PartialOrd, Ord, Hash)]
pub struct NonEmptyVec<T>(Vec<T>);

impl<T> NonEmptyVec<T> {
    /// Creates a vector containing a single element.
    pub fn new(first: T) -> Self {
        Self(alloc::vec![first])
    }

    /// Creates a vector from a first element and any number of others.
    ///
    /// This is the infallible way to build from an iterator: the type of
    /// `first` proves there is at least one element.
    ///
    /// ```
    /// use neverempty::NonEmptyVec;
    ///
    /// let v = NonEmptyVec::from_first_and_rest(0, 1..=3);
    /// assert_eq!(v, [0, 1, 2, 3]);
    /// ```
    pub fn from_first_and_rest(first: T, rest: impl IntoIterator<Item = T>) -> Self {
        let rest = rest.into_iter();
        let mut vec = Vec::with_capacity(rest.size_hint().0.saturating_add(1));
        vec.push(first);
        vec.extend(rest);
        Self(vec)
    }

    /// Collects an iterator, or returns `None` if it yields nothing.
    ///
    /// `FromIterator` can't be implemented, because `collect` has no way to
    /// fail.
    ///
    /// ```
    /// use neverempty::NonEmptyVec;
    ///
    /// let evens = NonEmptyVec::try_from_iter((1..=4).filter(|n| n % 2 == 0));
    /// assert_eq!(evens.unwrap(), [2, 4]);
    /// assert!(NonEmptyVec::try_from_iter((1..=4).filter(|n| *n > 10)).is_none());
    /// ```
    pub fn try_from_iter(iter: impl IntoIterator<Item = T>) -> Option<Self> {
        let mut iter = iter.into_iter();
        let first = iter.next()?;
        Some(Self::from_first_and_rest(first, iter))
    }

    /// Wraps `vec`, or returns `None` if it is empty. Free: no copy.
    pub fn from_vec(vec: Vec<T>) -> Option<Self> {
        if vec.is_empty() {
            None
        } else {
            Some(Self(vec))
        }
    }

    /// Wraps `vec` without checking.
    ///
    /// # Safety
    ///
    /// `vec` must not be empty.
    pub unsafe fn from_vec_unchecked(vec: Vec<T>) -> Self {
        debug_assert!(!vec.is_empty());
        Self(vec)
    }

    /// Returns the elements as a plain slice, like [`Vec::as_slice`].
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    /// Returns the elements as a plain mutable slice, like
    /// [`Vec::as_mut_slice`].
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.0
    }

    /// Returns the elements as a non-empty slice. This is also what `Deref`
    /// gives.
    pub fn as_ne_slice(&self) -> &NonEmptySlice<T> {
        // SAFETY: the vector is never empty.
        unsafe { NonEmptySlice::new_unchecked(&self.0) }
    }

    /// Returns the elements as a mutable non-empty slice. This is also what
    /// `DerefMut` gives.
    pub fn as_mut_ne_slice(&mut self) -> &mut NonEmptySlice<T> {
        // SAFETY: the vector is never empty.
        unsafe { NonEmptySlice::new_mut_unchecked(&mut self.0) }
    }

    /// Read-only access to the inner `Vec`. There is deliberately no
    /// `as_mut_vec`, since `Vec::clear` would break the invariant.
    pub fn as_vec(&self) -> &Vec<T> {
        &self.0
    }

    /// Converts into a plain `Vec`, forgetting the guarantee. Free: no copy.
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }

    /// Returns how many elements fit without reallocating, like
    /// [`Vec::capacity`].
    pub fn capacity(&self) -> usize {
        self.0.capacity()
    }

    /// Reserves room for at least `additional` more elements, like
    /// [`Vec::reserve`].
    pub fn reserve(&mut self, additional: usize) {
        self.0.reserve(additional);
    }

    /// Shrinks the capacity as close to the length as possible, like
    /// [`Vec::shrink_to_fit`].
    pub fn shrink_to_fit(&mut self) {
        self.0.shrink_to_fit();
    }

    // Growing: always fine.

    /// Appends an element to the end.
    pub fn push(&mut self, value: T) {
        self.0.push(value);
    }

    /// Inserts an element at `index`, shifting the later ones to the right.
    ///
    /// # Panics
    ///
    /// Panics if `index > len`.
    pub fn insert(&mut self, index: usize, value: T) {
        self.0.insert(index, value);
    }

    /// Moves all elements of `other` to the end, leaving `other` empty.
    pub fn append(&mut self, other: &mut Vec<T>) {
        self.0.append(other);
    }

    /// Clones and appends all elements of `other`.
    pub fn extend_from_slice(&mut self, other: &[T])
    where
        T: Clone,
    {
        self.0.extend_from_slice(other);
    }

    // Shrinking: must never remove the last element.

    /// Removes the last element, unless it is the only one.
    ///
    /// Unlike [`Vec::pop`], `None` doesn't mean "empty". It means the vector
    /// has one element left, which is never removed.
    pub fn pop(&mut self) -> Option<T> {
        if self.0.len() > 1 { self.0.pop() } else { None }
    }

    /// Removes and returns the element at `index`, unless it is the only one.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len`.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        let len = self.0.len();
        assert!(
            index < len,
            "removal index (is {index}) should be < len (is {len})"
        );
        if len > 1 {
            Some(self.0.remove(index))
        } else {
            None
        }
    }

    /// Like [`remove`](Self::remove), but O(1): the last element takes the
    /// removed one's place.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len`.
    pub fn swap_remove(&mut self, index: usize) -> Option<T> {
        let len = self.0.len();
        assert!(
            index < len,
            "swap_remove index (is {index}) should be < len (is {len})"
        );
        if len > 1 {
            Some(self.0.swap_remove(index))
        } else {
            None
        }
    }

    /// Shortens the vector to `len` elements. The `NonZero` type makes
    /// truncating to zero impossible.
    pub fn truncate(&mut self, len: NonZero<usize>) {
        self.0.truncate(len.get());
    }

    /// Splits off `[at, len)` into a new `Vec`, keeping `[0, at)`.
    ///
    /// # Panics
    ///
    /// Panics if `at > len`.
    pub fn split_off(&mut self, at: NonZero<usize>) -> Vec<T> {
        self.0.split_off(at.get())
    }

    // Deduplication always keeps at least one element.

    /// Removes consecutive equal elements, like [`Vec::dedup`]. At least one
    /// element always remains.
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.0.dedup();
    }

    /// Removes consecutive elements with equal keys, like
    /// [`Vec::dedup_by_key`]. At least one element always remains.
    pub fn dedup_by_key<K: PartialEq>(&mut self, key: impl FnMut(&mut T) -> K) {
        self.0.dedup_by_key(key);
    }
}

/// Creates a [`NonEmptyVec`] from a list of elements, like [`vec!`](alloc::vec!).
///
/// An empty list doesn't match the macro, so it is rejected at compile time.
///
/// ```
/// let v = neverempty::ne_vec![1, 2, 3];
/// assert_eq!(v.len(), 3);
/// ```
///
/// ```compile_fail
/// let v: neverempty::NonEmptyVec<u8> = neverempty::ne_vec![];
/// ```
#[macro_export]
macro_rules! ne_vec {
    ($($x:expr),+ $(,)?) => {
        $crate::NonEmptyVec::from([$($x),+])
    };
}

impl<T> Deref for NonEmptyVec<T> {
    type Target = NonEmptySlice<T>;

    fn deref(&self) -> &NonEmptySlice<T> {
        self.as_ne_slice()
    }
}

impl<T> DerefMut for NonEmptyVec<T> {
    fn deref_mut(&mut self) -> &mut NonEmptySlice<T> {
        self.as_mut_ne_slice()
    }
}

impl<T> AsRef<NonEmptySlice<T>> for NonEmptyVec<T> {
    fn as_ref(&self) -> &NonEmptySlice<T> {
        self
    }
}

impl<T> AsMut<NonEmptySlice<T>> for NonEmptyVec<T> {
    fn as_mut(&mut self) -> &mut NonEmptySlice<T> {
        self
    }
}

impl<T> AsRef<[T]> for NonEmptyVec<T> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}

impl<T> AsMut<[T]> for NonEmptyVec<T> {
    fn as_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

// `Borrow` requires `Eq`, `Ord` and `Hash` to agree between the owned and
// borrowed forms. They do: everything delegates to `[T]`.

impl<T> Borrow<NonEmptySlice<T>> for NonEmptyVec<T> {
    fn borrow(&self) -> &NonEmptySlice<T> {
        self
    }
}

impl<T> BorrowMut<NonEmptySlice<T>> for NonEmptyVec<T> {
    fn borrow_mut(&mut self) -> &mut NonEmptySlice<T> {
        self
    }
}

impl<T> Borrow<[T]> for NonEmptyVec<T> {
    fn borrow(&self) -> &[T] {
        &self.0
    }
}

impl<T: Clone> NonEmptySlice<T> {
    /// Copies the elements into a new `NonEmptyVec`. `to_vec()`, from `[T]`,
    /// gives a plain `Vec` instead.
    pub fn to_ne_vec(&self) -> NonEmptyVec<T> {
        NonEmptyVec(self.as_slice().to_vec())
    }
}

/// Makes `ne_slice.to_owned()` return a `NonEmptyVec` and enables
/// `Cow<NonEmptySlice<T>>`, like `[T]` / `Vec<T>` in std.
impl<T: Clone> ToOwned for NonEmptySlice<T> {
    type Owned = NonEmptyVec<T>;

    fn to_owned(&self) -> NonEmptyVec<T> {
        self.to_ne_vec()
    }
}

impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
    type Error = EmptyError;

    fn try_from(vec: Vec<T>) -> Result<Self, EmptyError> {
        Self::from_vec(vec).ok_or(EmptyError)
    }
}

impl<T: Clone> TryFrom<&[T]> for NonEmptyVec<T> {
    type Error = EmptyError;

    fn try_from(slice: &[T]) -> Result<Self, EmptyError> {
        NonEmptySlice::new(slice)
            .map(ToOwned::to_owned)
            .ok_or(EmptyError)
    }
}

impl<T: Clone> From<&NonEmptySlice<T>> for NonEmptyVec<T> {
    fn from(slice: &NonEmptySlice<T>) -> Self {
        slice.to_owned()
    }
}

/// An empty array is rejected at compile time.
///
/// ```compile_fail,E0080
/// let v: neverempty::NonEmptyVec<u8> = neverempty::NonEmptyVec::from([]);
/// ```
impl<T, const N: usize> From<[T; N]> for NonEmptyVec<T> {
    fn from(array: [T; N]) -> Self {
        // Evaluated when `from` is instantiated for a concrete `N`, so
        // `N == 0` becomes a compile error. Note that `cargo check` doesn't
        // instantiate generics, so only `cargo build` reports it.
        const { assert!(N > 0, "cannot create a NonEmptyVec from an empty array") };
        Self(Vec::from(array))
    }
}

impl<T> From<NonEmptyVec<T>> for Vec<T> {
    fn from(vec: NonEmptyVec<T>) -> Self {
        vec.0
    }
}

impl<T: fmt::Debug> fmt::Debug for NonEmptyVec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T> Extend<T> for NonEmptyVec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<'a, T: Copy + 'a> Extend<&'a T> for NonEmptyVec<T> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<T> IntoIterator for NonEmptyVec<T> {
    type Item = T;
    type IntoIter = vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut NonEmptyVec<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;
    use std::collections::HashSet;

    #[test]
    fn construction() {
        assert_eq!(NonEmptyVec::new(1), [1][..]);
        assert_eq!(ne_vec![1, 2, 3], [1, 2, 3][..]);
        assert_eq!(NonEmptyVec::from_vec(Vec::<u8>::new()), None);
        assert_eq!(NonEmptyVec::try_from(Vec::<u8>::new()), Err(EmptyError));
        assert_eq!(NonEmptyVec::try_from(&[1, 2][..]).unwrap(), [1, 2][..]);
        assert_eq!(Vec::from(ne_vec![1, 2]), std::vec![1, 2]);
    }

    #[test]
    fn deref_chain() {
        let mut v = ne_vec![3, 1, 2];
        v.sort(); // from `[T]`
        assert_eq!(*v.first(), 1); // from `NonEmptySlice<T>`
        assert_eq!(v.len(), 3);
        assert_eq!(v[1], 2);
    }

    #[test]
    fn shrinking_keeps_one() {
        let mut v = ne_vec![1, 2, 3];
        assert_eq!(v.pop(), Some(3));
        assert_eq!(v.remove(0), Some(1));
        assert_eq!(v.pop(), None);
        assert_eq!(v.remove(0), None);
        assert_eq!(v.swap_remove(0), None);
        assert_eq!(v, [2][..]);
    }

    #[test]
    #[should_panic(expected = "removal index")]
    fn remove_out_of_bounds_panics_even_with_one_element() {
        ne_vec![1].remove(1);
    }

    #[test]
    fn truncate_and_split_off() {
        let mut v = ne_vec![1, 2, 3, 4];
        assert_eq!(v.split_off(NonZero::new(3).unwrap()), std::vec![4]);
        v.truncate(NonZero::<usize>::MIN);
        assert_eq!(v, [1][..]);
    }

    #[test]
    fn growing() {
        let mut v = NonEmptyVec::new(1);
        v.push(2);
        v.insert(0, 0);
        v.extend([3, 4]);
        v.extend(&[5]);
        v.extend_from_slice(&[6]);
        v.append(&mut std::vec![7]);
        assert_eq!(v, (0..=7).collect::<Vec<_>>());
    }

    #[test]
    fn dedup() {
        let mut v = ne_vec![1, 1, 1];
        v.dedup();
        assert_eq!(v, [1][..]);
    }

    #[test]
    fn to_owned_and_cow() {
        let slice = NonEmptySlice::new(&[1, 2]).unwrap();
        let owned: NonEmptyVec<i32> = slice.to_owned();
        assert_eq!(owned, [1, 2][..]);

        let mut cow = Cow::Borrowed(slice);
        cow.to_mut().push(3);
        assert_eq!(cow.into_owned(), [1, 2, 3][..]);
    }

    #[test]
    fn borrow_lookup() {
        let set: HashSet<NonEmptyVec<i32>> = [ne_vec![1, 2]].into();
        assert!(set.contains(&[1, 2][..]));
        assert!(set.contains(NonEmptySlice::new(&[1, 2]).unwrap()));
    }

    #[test]
    fn iteration() {
        let mut v = ne_vec![1, 2];
        for x in &mut v {
            *x *= 10;
        }
        assert_eq!((&v).into_iter().sum::<i32>(), 30);
        assert_eq!(v.into_iter().collect::<Vec<_>>(), std::vec![10, 20]);
    }
}
