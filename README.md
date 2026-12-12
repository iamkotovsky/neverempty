# neverempty

[![crates.io](https://img.shields.io/crates/v/neverempty.svg)](https://crates.io/crates/neverempty)
[![docs.rs](https://img.shields.io/docsrs/neverempty)](https://docs.rs/neverempty)
[![license](https://img.shields.io/crates/l/neverempty.svg)](#license)

Collections that are guaranteed to contain at least one element.

- `NonEmptySlice<T>`: an unsized slice type, used as `&NonEmptySlice<T>` just like `&[T]`.
- `NonEmptyVec<T>`: an owned, growable vector.
- `Box`, `Rc` and `Arc` of `NonEmptySlice<T>`: owned or shared fixed-size data.

Both deref to the standard types (`NonEmptyVec<T> → NonEmptySlice<T> → [T]`),
so the whole slice API works as usual. Methods whose result is guaranteed by
non-emptiness return values instead of `Option`s.

```rust
use neverempty::{NonEmptySlice, NonEmptyVec, ne_vec};

let mut v = ne_vec![3, 1, 2];
v.sort();                       // from `[T]`
assert_eq!(*v.first(), 1);      // `&T`, not `Option<&T>`
assert_eq!(v.len().get(), 3);   // `NonZero<usize>`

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
let boxed: Box<NonEmptySlice<i32>> = ne_vec![1, 2].into_boxed_slice();
let shared: Rc<NonEmptySlice<i32>> = boxed.into();
assert_eq!(*Rc::clone(&shared).first(), 1);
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
- **`no_std`.** `NonEmptySlice` needs only `core`. `NonEmptyVec` and the smart
  pointers need `alloc`.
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
