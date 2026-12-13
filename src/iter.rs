use core::cmp::Ordering;
use core::iter::{Chain, Cloned, Copied, Enumerate, Inspect, Map, Once, Rev, Zip};
use core::num::NonZero;
use core::slice;

use crate::NonEmptySlice;

const BROKEN: &str = "NonEmptyIter yielded no items";

/// An iterator that is guaranteed to yield at least one item.
///
/// It deliberately does **not** implement [`Iterator`]: calling `next` would
/// consume items and could leave it empty, breaking the guarantee. Instead it
/// offers the adapters that keep at least one item (`map`, `zip`, `chain`,
/// ...) and consumers that can't fail (`max`, `reduce`, `last`, ...) and
/// collects into non-empty collections.
///
/// For everything else, such as `filter` or `skip`, drop down to the
/// underlying std iterator with [`into_inner`](Self::into_inner) or by using
/// it anywhere an [`IntoIterator`] is accepted, like a `for` loop.
///
/// ```
/// use neverempty::NonEmptySlice;
///
/// let names = NonEmptySlice::new(&["ann", "bo"]).unwrap();
///
/// let longest: &str = names.ne_iter().copied().max_by_key(|s| s.len()); // no `Option`
/// assert_eq!(longest, "ann");
///
/// let short = names.ne_iter().into_inner().filter(|s| s.len() < 3).count();
/// assert_eq!(short, 1);
/// ```
///
/// With the `alloc` feature, [`collect`](Self::collect) builds non-empty
/// collections; see [`NonEmptyVec::into_ne_iter`](crate::NonEmptyVec::into_ne_iter).
//
// Invariant: the inner iterator yields at least one item. Nothing relies on it
// with `unsafe`: `Iterator` is a safe trait, so unsafe code must not trust an
// implementation's behaviour. Where the invariant matters, a broken one panics.
#[derive(Clone, Debug)]
#[must_use = "iterators are lazy and do nothing unless consumed"]
pub struct NonEmptyIter<I>(I);

impl<T, I: Iterator<Item = T>> NonEmptyIter<Chain<Once<T>, I>> {
    /// Creates a non-empty iterator from a first item and any number of
    /// others.
    pub fn from_first_and_rest(first: T, rest: impl IntoIterator<Item = T, IntoIter = I>) -> Self {
        NonEmptyIter(core::iter::once(first).chain(rest))
    }
}

impl<I: Iterator> NonEmptyIter<I> {
    /// Returns the underlying std iterator, forgetting the guarantee.
    pub fn into_inner(self) -> I {
        self.0
    }

    // Adapters that keep at least one item.

    /// Like [`Iterator::map`]: one output per input, so still non-empty.
    pub fn map<B, F: FnMut(I::Item) -> B>(self, f: F) -> NonEmptyIter<Map<I, F>> {
        NonEmptyIter(self.0.map(f))
    }

    /// Like [`Iterator::enumerate`]: pairs each item with its index.
    pub fn enumerate(self) -> NonEmptyIter<Enumerate<I>> {
        NonEmptyIter(self.0.enumerate())
    }

    /// Zips with another non-empty iterator, so the result is non-empty too.
    pub fn zip<J: Iterator>(self, other: NonEmptyIter<J>) -> NonEmptyIter<Zip<I, J>> {
        NonEmptyIter(self.0.zip(other.0))
    }

    /// Chains with any iterator: this one already yields at least one item.
    pub fn chain<J>(self, other: J) -> NonEmptyIter<Chain<I, J::IntoIter>>
    where
        J: IntoIterator<Item = I::Item>,
    {
        NonEmptyIter(self.0.chain(other))
    }

    /// Like [`Iterator::inspect`]: calls `f` on each item as it passes.
    pub fn inspect<F: FnMut(&I::Item)>(self, f: F) -> NonEmptyIter<Inspect<I, F>> {
        NonEmptyIter(self.0.inspect(f))
    }

    /// Like [`Iterator::copied`]: turns `&T` items into `T`.
    pub fn copied<'a, T: Copy + 'a>(self) -> NonEmptyIter<Copied<I>>
    where
        I: Iterator<Item = &'a T>,
    {
        NonEmptyIter(self.0.copied())
    }

    /// Like [`Iterator::cloned`]: turns `&T` items into `T` by cloning.
    pub fn cloned<'a, T: Clone + 'a>(self) -> NonEmptyIter<Cloned<I>>
    where
        I: Iterator<Item = &'a T>,
    {
        NonEmptyIter(self.0.cloned())
    }

    /// Like [`Iterator::rev`]: yields the items in reverse order.
    pub fn rev(self) -> NonEmptyIter<Rev<I>>
    where
        I: DoubleEndedIterator,
    {
        NonEmptyIter(self.0.rev())
    }

    // Consumers that can't fail.

    /// Returns the first item and the rest as a plain iterator.
    pub fn split_first(mut self) -> (I::Item, I) {
        let first = self.0.next().expect(BROKEN);
        (first, self.0)
    }

    /// Returns the first item, consuming the iterator.
    pub fn first(self) -> I::Item {
        self.split_first().0
    }

    /// Like [`Iterator::last`], without the `Option`.
    pub fn last(self) -> I::Item {
        self.0.last().expect(BROKEN)
    }

    /// Like [`Iterator::count`], but returns a [`NonZero`].
    pub fn count(self) -> NonZero<usize> {
        NonZero::new(self.0.count()).expect(BROKEN)
    }

    /// Like [`Iterator::max`], without the `Option`.
    pub fn max(self) -> I::Item
    where
        I::Item: Ord,
    {
        self.0.max().expect(BROKEN)
    }

    /// Like [`Iterator::min`], without the `Option`.
    pub fn min(self) -> I::Item
    where
        I::Item: Ord,
    {
        self.0.min().expect(BROKEN)
    }

    /// Like [`Iterator::max_by_key`], without the `Option`.
    pub fn max_by_key<B: Ord, F: FnMut(&I::Item) -> B>(self, f: F) -> I::Item {
        self.0.max_by_key(f).expect(BROKEN)
    }

    /// Like [`Iterator::min_by_key`], without the `Option`.
    pub fn min_by_key<B: Ord, F: FnMut(&I::Item) -> B>(self, f: F) -> I::Item {
        self.0.min_by_key(f).expect(BROKEN)
    }

    /// Like [`Iterator::max_by`], without the `Option`.
    pub fn max_by<F: FnMut(&I::Item, &I::Item) -> Ordering>(self, compare: F) -> I::Item {
        self.0.max_by(compare).expect(BROKEN)
    }

    /// Like [`Iterator::min_by`], without the `Option`.
    pub fn min_by<F: FnMut(&I::Item, &I::Item) -> Ordering>(self, compare: F) -> I::Item {
        self.0.min_by(compare).expect(BROKEN)
    }

    /// Like [`Iterator::reduce`], without the `Option`.
    pub fn reduce<F: FnMut(I::Item, I::Item) -> I::Item>(self, f: F) -> I::Item {
        self.0.reduce(f).expect(BROKEN)
    }

    /// Collects into a non-empty collection, such as [`NonEmptyVec`].
    ///
    /// [`NonEmptyVec`]: crate::NonEmptyVec
    pub fn collect<C: FromNonEmptyIterator<I::Item>>(self) -> C {
        C::from_ne_iter(self)
    }
}

/// Using a `NonEmptyIter` where an `IntoIterator` is expected (a `for` loop,
/// `zip`, `extend`, ...) gives the underlying std iterator.
impl<I: Iterator> IntoIterator for NonEmptyIter<I> {
    type Item = I::Item;
    type IntoIter = I;

    fn into_iter(self) -> I {
        self.0
    }
}

/// Conversion from a [`NonEmptyIter`], the non-empty counterpart of
/// [`FromIterator`]. Used by [`NonEmptyIter::collect`].
pub trait FromNonEmptyIterator<T>: Sized {
    /// Creates a value from a non-empty iterator.
    fn from_ne_iter<I: Iterator<Item = T>>(iter: NonEmptyIter<I>) -> Self;
}

impl<T> NonEmptySlice<T> {
    /// Like [`iter`](slice::Iter), but returns a [`NonEmptyIter`].
    pub fn ne_iter(&self) -> NonEmptyIter<slice::Iter<'_, T>> {
        NonEmptyIter(self.iter())
    }

    /// Like [`iter_mut`](slice::IterMut), but returns a [`NonEmptyIter`].
    pub fn ne_iter_mut(&mut self) -> NonEmptyIter<slice::IterMut<'_, T>> {
        NonEmptyIter(self.iter_mut())
    }
}

#[cfg(feature = "alloc")]
mod alloc_impls {
    use alloc::boxed::Box;
    use alloc::rc::Rc;
    #[cfg(target_has_atomic = "ptr")]
    use alloc::sync::Arc;
    use alloc::vec::{self, Vec};

    use super::{BROKEN, FromNonEmptyIterator, NonEmptyIter};
    use crate::{NonEmptySlice, NonEmptyVec};

    impl<T> NonEmptyVec<T> {
        /// Like [`into_iter`](IntoIterator::into_iter), but returns a
        /// [`NonEmptyIter`].
        ///
        /// ```
        /// use neverempty::{NonEmptyVec, ne_vec};
        ///
        /// let names = ne_vec!["ann".to_string(), "bo".to_string()];
        ///
        /// let lens: NonEmptyVec<usize> = names.ne_iter().map(String::len).collect();
        /// assert_eq!(lens, [3, 2]);
        ///
        /// let shouted: NonEmptyVec<String> = names.into_ne_iter().map(|s| s + "!").collect();
        /// assert_eq!(shouted, ["ann!", "bo!"]);
        /// ```
        pub fn into_ne_iter(self) -> NonEmptyIter<vec::IntoIter<T>> {
            NonEmptyIter(self.into_iter())
        }
    }

    impl<T> NonEmptySlice<T> {
        /// Like [`into_iter`](IntoIterator::into_iter) on a box, but returns a
        /// [`NonEmptyIter`].
        pub fn into_ne_iter(self: Box<Self>) -> NonEmptyIter<vec::IntoIter<T>> {
            self.into_ne_vec().into_ne_iter()
        }
    }

    impl<T> FromNonEmptyIterator<T> for NonEmptyVec<T> {
        fn from_ne_iter<I: Iterator<Item = T>>(iter: NonEmptyIter<I>) -> Self {
            // Collecting into a `Vec` keeps std's optimizations (exact
            // preallocation, in-place collect). The emptiness check can't be
            // skipped with `from_vec_unchecked`: that would trust a safe
            // trait's behaviour in `unsafe` code.
            let vec: Vec<T> = iter.into_inner().collect();
            NonEmptyVec::from_vec(vec).expect(BROKEN)
        }
    }

    impl<T> FromNonEmptyIterator<T> for Box<NonEmptySlice<T>> {
        fn from_ne_iter<I: Iterator<Item = T>>(iter: NonEmptyIter<I>) -> Self {
            NonEmptyVec::from_ne_iter(iter).into_ne_boxed_slice()
        }
    }

    impl<T> FromNonEmptyIterator<T> for Rc<NonEmptySlice<T>> {
        fn from_ne_iter<I: Iterator<Item = T>>(iter: NonEmptyIter<I>) -> Self {
            NonEmptyVec::from_ne_iter(iter).into()
        }
    }

    #[cfg(target_has_atomic = "ptr")]
    impl<T> FromNonEmptyIterator<T> for Arc<NonEmptySlice<T>> {
        fn from_ne_iter<I: Iterator<Item = T>>(iter: NonEmptyIter<I>) -> Self {
            NonEmptyVec::from_ne_iter(iter).into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice() -> &'static NonEmptySlice<i32> {
        NonEmptySlice::new(&[3, 1, 2]).unwrap()
    }

    #[test]
    fn consumers() {
        assert_eq!(*slice().ne_iter().max(), 3);
        assert_eq!(*slice().ne_iter().min(), 1);
        assert_eq!(*slice().ne_iter().last(), 2);
        assert_eq!(*slice().ne_iter().first(), 3);
        assert_eq!(slice().ne_iter().count().get(), 3);
        assert_eq!(slice().ne_iter().copied().reduce(|a, b| a + b), 6);
        assert_eq!(*slice().ne_iter().max_by_key(|n| -**n), 1);
        assert_eq!(*slice().ne_iter().min_by(|a, b| b.cmp(a)), 3);

        let (first, rest) = slice().ne_iter().split_first();
        assert_eq!((*first, rest.count()), (3, 2));
    }

    #[test]
    fn single_item() {
        let one = NonEmptySlice::from_ref(&7);
        assert_eq!(*one.ne_iter().max(), 7);
        assert_eq!(one.ne_iter().count().get(), 1);
    }

    #[test]
    fn adapters_chain_lazily() {
        let mut seen = 0;
        let total = slice()
            .ne_iter()
            .inspect(|_| seen += 1)
            .rev()
            .enumerate()
            .map(|(i, n)| i as i32 * 10 + n)
            .chain([100])
            .max();
        assert_eq!(total, 100);
        assert_eq!(seen, 3);
    }

    #[test]
    fn zip_two_non_empty() {
        let names = NonEmptySlice::new(&["a", "b", "c"]).unwrap();
        let (n, name) = slice().ne_iter().zip(names.ne_iter()).max();
        assert_eq!((*n, *name), (3, "a"));
    }

    #[test]
    fn iter_mut() {
        let mut data = [1, 2];
        let ne = NonEmptySlice::new_mut(&mut data).unwrap();
        ne.ne_iter_mut().map(|n| *n *= 10).last();
        assert_eq!(data, [10, 20]);
    }

    #[test]
    fn dropping_down_to_std() {
        let mut sum = 0;
        for n in slice().ne_iter() {
            sum += n;
        }
        assert_eq!(sum, 6);
        assert_eq!(
            slice().ne_iter().into_inner().filter(|n| **n > 1).count(),
            2
        );
    }

    #[test]
    fn from_first_and_rest() {
        assert_eq!(NonEmptyIter::from_first_and_rest(1, [5, 2]).max(), 5);
        assert_eq!(NonEmptyIter::from_first_and_rest(1, []).max(), 1);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn collect() {
        use crate::{NonEmptyVec, ne_vec};
        use std::boxed::Box;
        use std::rc::Rc;
        use std::string::{String, ToString};
        use std::sync::Arc;

        let v: NonEmptyVec<String> = slice().ne_iter().map(|n| n.to_string()).collect();
        assert_eq!(v, ["3", "1", "2"]);

        let b: Box<NonEmptySlice<i32>> = v.ne_iter().map(String::len).map(|n| n as i32).collect();
        let r: Rc<NonEmptySlice<i32>> = b.ne_iter().copied().collect();
        let a: Arc<NonEmptySlice<i32>> = r.ne_iter().copied().collect();
        assert_eq!(*a, [1, 1, 1]);

        let owned: NonEmptyVec<String> = v.into_ne_iter().map(|s| s + "!").collect();
        assert_eq!(owned, ["3!", "1!", "2!"]);

        let from_box: NonEmptyVec<i32> = b.into_ne_iter().rev().collect();
        assert_eq!(from_box, [1, 1, 1]);

        assert_eq!(ne_vec![1, 2].into_ne_iter().max(), 2);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn map_calls_in_order_with_state() {
        use crate::{NonEmptyVec, ne_vec};

        let mut seen = 0;
        let v: NonEmptyVec<_> = ne_vec!['a', 'b', 'c']
            .into_ne_iter()
            .map(|c| {
                seen += 1;
                (seen, c)
            })
            .collect();
        assert_eq!(v, [(1, 'a'), (2, 'b'), (3, 'c')]);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn collect_panic_drops_everything_once() {
        use crate::{NonEmptyVec, ne_vec};
        use std::string::ToString;

        // Under Miri this catches leaks and double drops if `map` panics
        // halfway through an in-place collect.
        let v = ne_vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let result = std::panic::catch_unwind(|| {
            v.into_ne_iter()
                .map(|s| {
                    assert_ne!(s, "b");
                    s + "!"
                })
                .collect::<NonEmptyVec<_>>()
        });
        assert!(result.is_err());
    }
}
