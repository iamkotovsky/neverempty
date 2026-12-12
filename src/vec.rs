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
// Invariant: the inner `Vec` is never empty. `as_slice` relies on it with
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

    /// Applies `f` to every element, keeping the vector non-empty.
    ///
    /// Like [`array::map`](https://doc.rust-lang.org/std/primitive.array.html#method.map),
    /// this exists because `iter().map(f).collect()` can't return a
    /// `NonEmptyVec`. To map by reference without consuming the vector, use
    /// `v.as_slice().map(f)`, which calls [`NonEmptySlice::map`].
    ///
    /// ```
    /// use neverempty::ne_vec;
    ///
    /// let v = ne_vec![1, 2, 3].map(|n| n * 10);
    /// assert_eq!(v, [10, 20, 30]);
    /// ```
    ///
    /// `v.map(f)` consumes `v`, so using it afterwards doesn't compile:
    ///
    /// ```compile_fail,E0382
    /// let v = neverempty::ne_vec!["a".to_string()];
    /// let lens = v.map(|s| s.len());
    /// assert_eq!(v.len().get(), 1);
    /// ```
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> NonEmptyVec<U> {
        // `map` keeps the length, so the result is non-empty. Collecting from
        // `Vec::into_iter` lets std reuse the allocation when `T` and `U` have
        // compatible layouts.
        NonEmptyVec(self.0.into_iter().map(f).collect())
    }

    /// Returns `None` if `vec` is empty.
    pub fn from_vec(vec: Vec<T>) -> Option<Self> {
        if vec.is_empty() { None } else { Some(Self(vec)) }
    }

    /// # Safety
    ///
    /// `vec` must not be empty.
    pub unsafe fn from_vec_unchecked(vec: Vec<T>) -> Self {
        debug_assert!(!vec.is_empty());
        Self(vec)
    }

    pub fn as_slice(&self) -> &NonEmptySlice<T> {
        // SAFETY: the vector is never empty.
        unsafe { NonEmptySlice::new_unchecked(&self.0) }
    }

    pub fn as_mut_slice(&mut self) -> &mut NonEmptySlice<T> {
        // SAFETY: the vector is never empty.
        unsafe { NonEmptySlice::new_mut_unchecked(&mut self.0) }
    }

    /// Read-only access to the inner `Vec`. There is deliberately no
    /// `as_mut_vec`, since `Vec::clear` would break the invariant.
    pub fn as_vec(&self) -> &Vec<T> {
        &self.0
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0
    }

    pub fn capacity(&self) -> usize {
        self.0.capacity()
    }

    pub fn reserve(&mut self, additional: usize) {
        self.0.reserve(additional);
    }

    pub fn shrink_to_fit(&mut self) {
        self.0.shrink_to_fit();
    }

    // Growing: always fine.

    pub fn push(&mut self, value: T) {
        self.0.push(value);
    }

    /// # Panics
    ///
    /// Panics if `index > len`.
    pub fn insert(&mut self, index: usize, value: T) {
        self.0.insert(index, value);
    }

    pub fn append(&mut self, other: &mut Vec<T>) {
        self.0.append(other);
    }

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
        assert!(index < len, "removal index (is {index}) should be < len (is {len})");
        if len > 1 { Some(self.0.remove(index)) } else { None }
    }

    /// Like [`remove`](Self::remove), but O(1): the last element takes the
    /// removed one's place.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len`.
    pub fn swap_remove(&mut self, index: usize) -> Option<T> {
        let len = self.0.len();
        assert!(index < len, "swap_remove index (is {index}) should be < len (is {len})");
        if len > 1 { Some(self.0.swap_remove(index)) } else { None }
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

    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.0.dedup();
    }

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
/// assert_eq!(v.len().get(), 3);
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
        self.as_slice()
    }
}

impl<T> DerefMut for NonEmptyVec<T> {
    fn deref_mut(&mut self) -> &mut NonEmptySlice<T> {
        self.as_mut_slice()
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

impl<T> NonEmptySlice<T> {
    /// Applies `f` to a reference to every element, collecting the results
    /// into a new `NonEmptyVec`.
    ///
    /// On a `NonEmptyVec`, `v.map(f)` resolves to the consuming
    /// [`NonEmptyVec::map`] instead, because inherent methods on the outer
    /// type win over methods reached through deref. Borrow explicitly with
    /// `v.as_slice().map(f)`, like `Option::as_ref().map(f)`.
    ///
    /// ```
    /// use neverempty::ne_vec;
    ///
    /// let names = ne_vec!["ab".to_string(), "c".to_string()];
    /// let lens = names.as_slice().map(String::len);
    /// assert_eq!(lens, [2, 1]);
    /// assert_eq!(names.len().get(), 2); // still usable
    /// ```
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> NonEmptyVec<U> {
        // `map` keeps the length, so the result is non-empty.
        NonEmptyVec(self.iter().map(f).collect())
    }
}

/// Makes `ne_slice.to_owned()` return a `NonEmptyVec` and enables
/// `Cow<NonEmptySlice<T>>`, like `[T]` / `Vec<T>` in std.
impl<T: Clone> ToOwned for NonEmptySlice<T> {
    type Owned = NonEmptyVec<T>;

    fn to_owned(&self) -> NonEmptyVec<T> {
        NonEmptyVec(self.as_slice().to_vec())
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
        NonEmptySlice::new(slice).map(ToOwned::to_owned).ok_or(EmptyError)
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
        assert_eq!(v.len().get(), 3);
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

    #[test]
    fn map_changes_the_element_type() {
        let v: NonEmptyVec<String> = ne_vec![1, 22].map(|n| n.to_string());
        assert_eq!(v, ["1", "22"]);
        assert_eq!(*v.first(), "1");
    }

    #[test]
    fn slice_map_borrows() {
        let v = ne_vec!["a".to_string(), "bc".to_string()];
        assert_eq!(v.as_slice().map(String::len), [1, 2]);
        assert_eq!(v.as_slice().map(|s| s.to_uppercase()), ["A", "BC"]);

        let boxed: Box<NonEmptySlice<String>> = v.into_boxed_slice();
        assert_eq!(boxed.map(String::len), [1, 2]); // through Box's deref, borrows
        assert_eq!(boxed.len().get(), 2);
    }

    #[test]
    fn map_calls_in_order_with_state() {
        let mut seen = 0;
        let v = ne_vec!['a', 'b', 'c'].map(|c| {
            seen += 1;
            (seen, c)
        });
        assert_eq!(v, [(1, 'a'), (2, 'b'), (3, 'c')]);
    }

    #[test]
    fn map_panic_drops_everything_once() {
        // Under Miri this catches leaks and double drops if `f` panics halfway.
        let v = ne_vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let result = std::panic::catch_unwind(|| {
            v.map(|s| {
                assert_ne!(s, "b");
                s + "!"
            })
        });
        assert!(result.is_err());
    }
}
