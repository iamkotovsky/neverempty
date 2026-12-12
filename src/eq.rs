//! Cross-type equality: `NonEmptySlice` and `NonEmptyVec` compare equal to
//! any slice-like value with equal elements, in both directions, matching
//! what std provides between `[T]`, `[T; N]` and `Vec<T>`.

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

#[cfg(feature = "alloc")]
use crate::NonEmptyVec;
use crate::NonEmptySlice;

/// Implements `Lhs == Rhs`, where `Lhs` holds `T` and `Rhs` holds `U`, by
/// comparing both sides as slices. Extra generic parameters go in brackets.
macro_rules! impl_slice_eq {
    ([$($generics:tt)*] $Lhs:ty, $Rhs:ty) => {
        impl<T: PartialEq<U>, U, $($generics)*> PartialEq<$Rhs> for $Lhs {
            fn eq(&self, other: &$Rhs) -> bool {
                AsRef::<[T]>::as_ref(self) == AsRef::<[U]>::as_ref(other)
            }
        }
    };
}

impl_slice_eq!([] NonEmptySlice<T>, NonEmptySlice<U>);
impl_slice_eq!([] NonEmptySlice<T>, [U]);
impl_slice_eq!([] [T], NonEmptySlice<U>);
impl_slice_eq!([const N: usize] NonEmptySlice<T>, [U; N]);
impl_slice_eq!([const N: usize] [T; N], NonEmptySlice<U>);

#[cfg(feature = "alloc")]
mod alloc_impls {
    use super::*;

    impl_slice_eq!([] NonEmptyVec<T>, NonEmptyVec<U>);
    impl_slice_eq!([] NonEmptyVec<T>, NonEmptySlice<U>);
    impl_slice_eq!([] NonEmptySlice<T>, NonEmptyVec<U>);
    impl_slice_eq!([] NonEmptyVec<T>, [U]);
    impl_slice_eq!([] [T], NonEmptyVec<U>);
    impl_slice_eq!([const N: usize] NonEmptyVec<T>, [U; N]);
    impl_slice_eq!([const N: usize] [T; N], NonEmptyVec<U>);
    impl_slice_eq!([] NonEmptyVec<T>, Vec<U>);
    impl_slice_eq!([] Vec<T>, NonEmptyVec<U>);
    impl_slice_eq!([] NonEmptySlice<T>, Vec<U>);
    impl_slice_eq!([] Vec<T>, NonEmptySlice<U>);
}

#[cfg(test)]
mod tests {
    use crate::NonEmptySlice;

    #[test]
    fn slice() {
        let s = NonEmptySlice::new(&[1, 2]).unwrap();
        assert_eq!(*s, [1, 2]);
        assert_eq!([1, 2], *s);
        assert_eq!(*s, [1, 2][..]);
        assert_eq!([1, 2][..], *s);
        assert_ne!(*s, [1, 2, 3]);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn vec() {
        use crate::ne_vec;
        use std::vec;

        let v = ne_vec![1, 2];
        let s = NonEmptySlice::new(&[1, 2]).unwrap();
        assert_eq!(v, ne_vec![1, 2]);
        assert_eq!(v, [1, 2]);
        assert_eq!([1, 2], v);
        assert_eq!(v, [1, 2][..]);
        assert_eq!([1, 2][..], v);
        assert_eq!(v, vec![1, 2]);
        assert_eq!(vec![1, 2], v);
        assert_eq!(v, *s);
        assert_eq!(*s, v);
        assert_eq!(*s, vec![1, 2]);
        assert_eq!(vec![1, 2], *s);
        assert_ne!(v, [2, 1]);
    }

    #[test]
    fn different_element_types() {
        // `T: PartialEq<U>` lets `&str` compare with `String`, like std.
        let names = ["a".to_string()];
        let ne = NonEmptySlice::new(&names).unwrap();
        assert_eq!(*ne, ["a"]);
    }
}
