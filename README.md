# neverempty

[![CI](https://github.com/iamkotovsky/neverempty/actions/workflows/ci.yml/badge.svg)](https://github.com/iamkotovsky/neverempty/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/neverempty.svg)](https://crates.io/crates/neverempty)
[![docs.rs](https://img.shields.io/docsrs/neverempty)](https://docs.rs/neverempty)
[![license](https://img.shields.io/crates/l/neverempty.svg)](#license)

Collections that are guaranteed to contain at least one element.

- `NonEmptySlice<T>`: an unsized slice type, used as `&NonEmptySlice<T>` just like `&[T]`.
- `NonEmptyVec<T>`: an owned, growable vector.
- `Box`, `Rc` and `Arc` of `NonEmptySlice<T>`: owned or shared fixed-size data.
- `NonEmptyIter<I>`: an iterator that yields at least one item, for `map`,
  `zip`, `max`, `reduce` and `collect` without losing the guarantee.

Both deref to the standard types (`NonEmptyVec<T> → NonEmptySlice<T> → [T]`),
so the whole slice API works as usual. Methods whose result is guaranteed by
non-emptiness return values instead of `Option`s.

Methods with std names return std types, so existing `Vec` and slice code
keeps compiling: `as_slice()` gives `&[T]`, `into_vec()` a `Vec<T>`, `len()`
a `usize`. Methods prefixed `ne_` return the non-empty types instead:
`as_ne_slice()`, `into_ne_vec()`, `into_ne_boxed_slice()`, `ne_iter()`,
`ne_len()`.

```rust
use neverempty::{NonEmptySlice, NonEmptyVec, ne_vec};

let mut v = ne_vec![3, 1, 2];
v.sort();                       // from `[T]`
assert_eq!(*v.first(), 1);      // `&T`, not `Option<&T>`
assert_eq!(v.len(), 3);         // `usize`, like `Vec`
assert_eq!(6 / v.ne_len(), 2);  // `NonZero<usize>`: no division-by-zero check

// Shrinking never removes the last element.
assert_eq!(v.pop(), Some(3));
assert_eq!(v.pop(), Some(2));
assert_eq!(v.pop(), None);

// Borrow existing data without copying.
let data = [10, 20];
let slice: &NonEmptySlice<i32> = NonEmptySlice::new(&data).unwrap();
assert_eq!(*slice.last(), 20);

// Fallible conversion from standard collections.
assert!(NonEmptyVec::<i32>::try_from(Vec::new()).is_err());

// Smart pointers, for data that won't grow or is shared.
use std::rc::Rc;
let boxed: Box<NonEmptySlice<i32>> = ne_vec![1, 2].into_ne_boxed_slice();
let shared: Rc<NonEmptySlice<i32>> = boxed.into();
assert_eq!(*Rc::clone(&shared).first(), 1);

// Transform without losing the guarantee.
let names = ne_vec!["ann".to_string(), "bo".to_string()];
let lens: NonEmptyVec<usize> = names.ne_iter().map(String::len).collect();
let longest: &String = names.ne_iter().max_by_key(|s| s.len()); // no `Option`
assert_eq!((lens, longest.as_str()), (ne_vec![3, 2], "ann"));
```

## Features

- **Zero-cost views.** `NonEmptySlice<T>` is `#[repr(transparent)]` over `[T]`.
  Creating one is a length check and a pointer cast, and `NonEmptyVec` derefs
  to it without copying.
- **Compile-time checks where possible.** `ne_vec![]` and
  `NonEmptyVec::from([])` are compile errors, and `truncate`/`split_off` take
  `NonZero<usize>`.
- **Works with the standard library.** `ToOwned` (so `Cow<NonEmptySlice<T>>`
  works), `Borrow<[T]>` (so a `HashSet<NonEmptyVec<T>>` can be searched with a
  `&[T]`), `TryFrom`, `Extend`, `IntoIterator`, comparisons and hashing that
  match `[T]`.
- **Smart pointers.** `Box<NonEmptySlice<T>>` converts to and from
  `NonEmptyVec<T>`, `Box<[T]>` and `Box<[T; N]>` without copying, and is
  `Clone` and iterable by value. `Rc` and `Arc` convert to and from
  `Rc<[T]>`/`Arc<[T]>` with `from_rc`/`into_rc_slice` (and the `Arc`
  equivalents), keeping the allocation and reference counts.
- **Non-empty iterators.** `ne_iter()`, `ne_iter_mut()` and `into_ne_iter()`
  return a `NonEmptyIter`, which offers only the adapters that keep at least
  one item (`map`, `enumerate`, `zip`, `chain`, `rev`, ...), consumers without
  `Option` (`max`, `min`, `reduce`, `last`, `count`, ...) and `collect` into
  `NonEmptyVec` or a smart pointer. It deliberately isn't an `Iterator`, since
  `next` could empty it; `into_inner()` gives the std iterator back for
  `filter` and friends.
- **`no_std`.** `NonEmptySlice` and `NonEmptyIter` need only `core`.
  `NonEmptyVec`, the smart pointers and `collect` need `alloc`.
- **Tested under [Miri](https://github.com/rust-lang/miri).**

## Cargo features

| Feature | Default | Enables |
|---|---|---|
| `alloc` | yes | `NonEmptyVec`, `ne_vec!`, and `Box`/`Rc`/`Arc` support |

For `no_std` without an allocator:

```toml
[dependencies]
neverempty = { version = "0.1", default-features = false }
```

## Minimum supported Rust version

Rust 1.85 (edition 2024).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
