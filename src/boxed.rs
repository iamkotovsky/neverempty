use alloc::boxed::Box;
use alloc::vec::{self, Vec};

use crate::{EmptyError, NonEmptySlice, NonEmptyVec};

impl<T> NonEmptySlice<T> {
    /// Converts a boxed slice, or returns `None` if it is empty. The
    /// allocation is reused, not copied.
    pub fn from_boxed_slice(boxed: Box<[T]>) -> Option<Box<Self>> {
        if boxed.is_empty() {
            None
        } else {
            // SAFETY: just checked that the slice is non-empty.
            Some(unsafe { Self::from_boxed_slice_unchecked(boxed) })
        }
    }

    /// Converts a boxed slice without checking. The allocation is reused.
    ///
    /// # Safety
    ///
    /// `boxed` must not be empty.
    pub unsafe fn from_boxed_slice_unchecked(boxed: Box<[T]>) -> Box<Self> {
        debug_assert!(!boxed.is_empty());
        let raw = Box::into_raw(boxed) as *mut Self;
        // SAFETY: `raw` comes from `Box::into_raw` and is reclaimed exactly
        // once. `NonEmptySlice<T>` is `repr(transparent)` over `[T]`, so the
        // cast keeps the length and the new box frees the memory with the
        // same layout it was allocated with. The caller guarantees the
        // invariant.
        unsafe { Box::from_raw(raw) }
    }

    /// Converts into a plain boxed slice, forgetting the guarantee. Free: no
    /// copy, no reallocation.
    pub fn into_boxed_slice(self: Box<Self>) -> Box<[T]> {
        let raw = Box::into_raw(self) as *mut [T];
        // SAFETY: the reverse of `from_boxed_slice_unchecked`, and `[T]` has
        // no invariant to uphold.
        unsafe { Box::from_raw(raw) }
    }

    /// Converts into a plain `Vec`, like `<[T]>::into_vec`. Free: no copy,
    /// no reallocation.
    pub fn into_vec(self: Box<Self>) -> Vec<T> {
        self.into_boxed_slice().into_vec()
    }

    /// Converts into a `NonEmptyVec`. Free: no copy, no reallocation.
    pub fn into_ne_vec(self: Box<Self>) -> NonEmptyVec<T> {
        // SAFETY: the box is non-empty, so the vector is too.
        unsafe { NonEmptyVec::from_vec_unchecked(self.into_vec()) }
    }
}

impl<T> NonEmptyVec<T> {
    /// Converts into a plain boxed slice, like [`Vec::into_boxed_slice`].
    ///
    /// [`Vec::into_boxed_slice`]: alloc::vec::Vec::into_boxed_slice
    pub fn into_boxed_slice(self) -> Box<[T]> {
        self.into_vec().into_boxed_slice()
    }

    /// Converts into a boxed non-empty slice.
    ///
    /// Like [`Vec::into_boxed_slice`], this drops any excess capacity, which
    /// may reallocate.
    ///
    /// [`Vec::into_boxed_slice`]: alloc::vec::Vec::into_boxed_slice
    pub fn into_ne_boxed_slice(self) -> Box<NonEmptySlice<T>> {
        // SAFETY: the vector is non-empty, so the boxed slice is too.
        unsafe { NonEmptySlice::from_boxed_slice_unchecked(self.into_boxed_slice()) }
    }
}

impl<T> TryFrom<Box<[T]>> for Box<NonEmptySlice<T>> {
    // An empty `Box<[T]>` doesn't allocate, so there's nothing worth handing
    // back on failure.
    type Error = EmptyError;

    fn try_from(boxed: Box<[T]>) -> Result<Self, EmptyError> {
        NonEmptySlice::from_boxed_slice(boxed).ok_or(EmptyError)
    }
}

impl<T> From<NonEmptyVec<T>> for Box<NonEmptySlice<T>> {
    fn from(vec: NonEmptyVec<T>) -> Self {
        vec.into_ne_boxed_slice()
    }
}

impl<T: Clone> From<&NonEmptySlice<T>> for Box<NonEmptySlice<T>> {
    fn from(slice: &NonEmptySlice<T>) -> Self {
        NonEmptyVec::from(slice).into_ne_boxed_slice()
    }
}

/// An empty array is rejected at compile time.
///
/// ```compile_fail,E0080
/// let b: Box<neverempty::NonEmptySlice<u8>> = [].into();
/// ```
impl<T, const N: usize> From<[T; N]> for Box<NonEmptySlice<T>> {
    fn from(array: [T; N]) -> Self {
        // `NonEmptyVec::from` rejects `N == 0`.
        NonEmptyVec::from(array).into_ne_boxed_slice()
    }
}

/// Reuses the allocation. An empty array is rejected at compile time.
///
/// ```compile_fail,E0080
/// let b: Box<neverempty::NonEmptySlice<u8>> = Box::new([]).into();
/// ```
impl<T, const N: usize> From<Box<[T; N]>> for Box<NonEmptySlice<T>> {
    fn from(boxed: Box<[T; N]>) -> Self {
        const { assert!(N > 0, "cannot create a NonEmptySlice from an empty array") };
        // SAFETY: `N > 0` is checked at compile time. The argument coerces
        // from `Box<[T; N]>` to `Box<[T]>`.
        unsafe { NonEmptySlice::from_boxed_slice_unchecked(boxed) }
    }
}

impl<T> From<Box<NonEmptySlice<T>>> for Box<[T]> {
    fn from(boxed: Box<NonEmptySlice<T>>) -> Self {
        boxed.into_boxed_slice()
    }
}

impl<T> From<Box<NonEmptySlice<T>>> for NonEmptyVec<T> {
    fn from(boxed: Box<NonEmptySlice<T>>) -> Self {
        boxed.into_ne_vec()
    }
}

// `Box<T>: Clone` requires `T: Clone`, which an unsized type can never be.
// std has the same hand-written impl for `Box<[T]>` and `Box<str>`.
impl<T: Clone> Clone for Box<NonEmptySlice<T>> {
    fn clone(&self) -> Self {
        Self::from(&**self)
    }
}

impl<T> IntoIterator for Box<NonEmptySlice<T>> {
    type Item = T;
    type IntoIter = vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ne_vec;
    use std::string::{String, ToString};
    use std::vec::Vec;

    /// Zero-sized types don't allocate, so `into_raw` gives a dangling
    /// pointer. Under Miri this checks every cast and drop handles that.
    #[test]
    fn zero_sized_types() {
        use std::rc::Rc;

        let v: NonEmptyVec<()> = ne_vec![(), (), ()];
        let b = v.clone().into_ne_boxed_slice();
        let b2 = b.clone();
        let back = NonEmptySlice::from_boxed_slice(b2.into_boxed_slice()).unwrap();
        let from_array: Box<NonEmptySlice<()>> = Box::new([(), ()]).into();
        let rc: Rc<NonEmptySlice<()>> = v.into();
        let rc2 = NonEmptySlice::from_rc(Rc::clone(&rc).into_rc_slice()).unwrap();
        assert_eq!(
            (b.len(), back.len(), from_array.len(), rc2.len()),
            (3, 3, 2, 3)
        );

        #[cfg(target_has_atomic = "ptr")]
        {
            use std::sync::Arc;
            let arc: Arc<NonEmptySlice<()>> = back.into_ne_vec().into();
            let collected: Box<NonEmptySlice<()>> = arc.ne_iter().copied().collect();
            assert_eq!(collected.len(), 3);
        }

        assert_eq!(b.into_iter().count(), 3);
    }

    #[test]
    fn from_vec_and_back() {
        let b = ne_vec![1, 2, 3].into_ne_boxed_slice();
        assert_eq!(*b.first(), 1); // derefs through Box to NonEmptySlice
        let mut v = b.clone().into_ne_vec();
        v.push(4);
        assert_eq!(v, [1, 2, 3, 4]);

        // Plain names give plain std types.
        let plain: Vec<i32> = b.clone().into_vec();
        let boxed: Box<[i32]> = b.into_boxed_slice();
        assert_eq!((plain, boxed), (std::vec![1, 2, 3], Box::from([1, 2, 3])));
        let boxed: Box<[i32]> = ne_vec![1].into_boxed_slice();
        assert_eq!(*boxed, [1]);
    }

    #[test]
    fn into_ne_boxed_slice_drops_excess_capacity() {
        let mut v = ne_vec![1];
        v.reserve(100);
        assert_eq!(v.into_ne_boxed_slice().into_ne_vec().capacity(), 1);
    }

    #[test]
    fn from_boxed_slice() {
        let empty: Box<[i32]> = Box::new([]);
        assert!(NonEmptySlice::from_boxed_slice(empty).is_none());
        assert_eq!(
            Box::<NonEmptySlice<i32>>::try_from(Box::<[i32]>::from([])),
            Err(EmptyError)
        );

        let raw: Box<[i32]> = Box::new([1, 2]);
        let addr = raw.as_ptr();
        let b = Box::<NonEmptySlice<i32>>::try_from(raw).unwrap();
        assert_eq!(b.as_ptr(), addr, "the allocation must be reused");
        let back: Box<[i32]> = b.into();
        assert_eq!(back.as_ptr(), addr);
    }

    #[test]
    fn other_constructors() {
        let a: Box<NonEmptySlice<i32>> = [1, 2].into();
        let b: Box<NonEmptySlice<i32>> = NonEmptySlice::new(&[1, 2]).unwrap().into();
        assert_eq!(a, b);

        let array = Box::new([1, 2]);
        let addr = array.as_ptr();
        let c: Box<NonEmptySlice<i32>> = array.into();
        assert_eq!(c.as_ptr(), addr, "the allocation must be reused");
        assert_eq!(a, c);
    }

    #[test]
    fn clone_is_deep() {
        let a: Box<NonEmptySlice<String>> = ["x".to_string(), "y".to_string()].into();
        let mut b = a.clone();
        b.first_mut().push('!');
        assert_eq!(*a.first(), "x");
        assert_eq!(*b.first(), "x!");
    }

    #[test]
    fn into_iter_by_value() {
        let b: Box<NonEmptySlice<String>> = ["a".to_string(), "b".to_string()].into();
        let owned: Vec<String> = b.into_iter().collect();
        assert_eq!(owned, ["a", "b"]);
    }

    #[test]
    fn partially_consumed_iterator_drops_the_rest() {
        let b: Box<NonEmptySlice<String>> = ["a".to_string(), "b".to_string()].into();
        let mut iter = b.into_iter();
        assert_eq!(iter.next().as_deref(), Some("a"));
        // `iter` is dropped here with "b" still inside; Miri checks for leaks.
    }
}
