# Changelog

## Unreleased

### Improvements

- Added `From` implementations to convert `UniqueMmioPointer<T>` to `NonNull<T>`, `*mut T` or
  `*const T`, and `SharedMmioPointer<T>` to `*const T`.
- Allow `PhysicalInstance<[T]>` to be used, via the new `Pointee` trait. Added new methods
  `size_of_val`, `metadata` and `new_with_metadata` to `PhysicalInstance` to support this.

## 0.4.1

### Bugfixes

- Fixed a soundness bug in `field!` where the first argument was evaluated multiple times, which
  could produce aliased `UniqueMmioPointer`s. Nested `field!` calls now also work in Edition 2024.

### 0.4.0

### Breaking changes

- Fixed soundness bug: `split_some` was implemented on `SharedMmioPointer<[T]>` rather than
  `UniqueMmioPointer<[T]>`. It is now only implemented on `UniqueMmioPointer<[T]>`. This is
  technically a breaking change, but any code calling it on a `SharedMmioPointer` before was
  unsound.
- Fixed soundness bug: removed `Deref<Target = SharedMmioPointer<'a, T>>` from
  `UniqueMmioPointer<'a, T>`, which allowed copying out a `SharedMmioPointer<'a, T>` that outlived
  the borrow of the `UniqueMmioPointer` and coexisted with mutable accesses. Added
  `UniqueMmioPointer::as_shared` (returning `SharedMmioPointer<'_, T>` tied to `&self`), inherent
  `ptr`, `read`, `len`, `is_empty`, and `as_slice` methods on `UniqueMmioPointer`, and updated
  `field_shared!` to use `as_shared`.

### Bugfixes

- Fixed soundness bug in `MmioOps::read` and `MmioOps::write`: check that pointers to 2-, 4-, and
  8-byte types are naturally aligned before calling `read_u16`/`read_u32`/`read_u64` or
  `write_u16`/`write_u32`/`write_u64`, falling back to `read_slice`/`write_slice` when unaligned.

## 0.3.2

### Bugfixes

- Fixed incorrect MSRV; it is now 1.88.
- Builds instrumented by the [Kani](https://github.com/model-checking/kani) model checker now use
  the volatile backend on `aarch64` too, since Kani cannot translate the inline assembly of the
  `aarch64` backend. Every other build is unchanged.

## 0.3.1

### Breaking changes

- `read_unsafe` methods on `UniqueMmioPointer` and `SharedMmioPointer` are now restricted to
  `T: Immutable + IntoBytes` in all cases. Likewise `write_unsafe` is restricted to
  `T: Immutable + IntoBytes`. This was previously the case on `aarch64` but is now true on all
  platforms. While this is technically a breaking change it shouldn't affect anyone using the crate
  as intended so we have opted not to treat it as semver-breaking.

### Improvements

- Added `custom-mmio` feature to allow the user of the crate to override how the underlying MMIO
  operations are done. This may be useful for faking devices for driver tests, or for virtual
  platforms where MMIO requires co-ordination with the hypervisor.

## 0.3.0

### Breaking changes

- Take `self` rather than `&mut self` for `UniqueMmioPointer::split`. The old behaviour can be
  achieved by calling `reborrow` first.
- Take `self` rather than `&self` for `SharedMmioPointer::split`. `SharedMmioPointer` is `Copy` so
  this should make no difference in most cases.

### Improvements

- Added `modify` and `modify_mut` methods to `UniqueMmioPointer<ReadWrite<T>>` and
  `UniqueMmioPointer<ReadPureWrite<T>>`.
- Added `get_range()` methods to `UniqueMmioPointer<[T]>`, `UniqueMmioPointer<[T; LEN]>`,
  `SharedMmioPointer<[T]>`, `SharedMmioPointer<[T; LEN]>`. These methods return a pointer to the
  subset of elements, specified by a `Range`.
- Added `iter()` methods to `UniqueMmioPointer<[T]>`, `UniqueMmioPointer<[T; LEN]>`,
  `SharedMmioPointer<[T]>`, `SharedMmioPointer<[T; LEN]>`. These methods return an iterator to the
  items of the pointer slices or arrays.

## 0.2.7

### Improvements

- Added `UniqueMmioPointer::split_some` for arrays and slices.

## 0.2.6

### Improvements

- Optimised implementation of `From<UniqueMmioPointer<[T; LEN]>>` for `[UniqueMmioPointer<T>; LEN]`.

## 0.2.5

### Improvements

- Added `UniqueMmioPointer::take` for arrays and slices, similar to `get` but taking ownership of
  the original pointer rather than borrowing it.
- Added implementation of `From` to convert from pointer to array to array of pointers.
- Implemented `Copy` for `SharedMmioPointer`.
- Extended lifetimes of values returned from `SharedMmioPointer::as_slice`,
  `SharedMmioPointer::get`, `SharedMmioPointer::split` and `field_shared!`. They are now tied only
  to the lifetime parameter of the original `SharedMmioPointer`, not the lifetime of the reference.

## 0.2.4

### Improvements

- Added `UniqueMmioPointer::as_mut_slice` and `SharedMmioPointer::as_slice` to convert from array
  pointer to slice pointer.
- Added implementations of `From` to convert from array pointers to slice pointers.
- Added implementations of `From` to convert from pointers to `T` to pointers to `[T; 1]` or `[T]`.
- Added `split_fields!` macro to split a `UniqueMmioPointer` to a struct into several
  `UniqueMmioPointer`s to its fields.

## 0.2.3

### Improvements

- Made many methods `const`, in particular:
  - `PhysicalInstance::new`
  - `PhysicalInstance::pa`
  - `SharedMmioPointer::child`
  - `SharedMmioPointer::get`
  - `SharedMmioPointer::new`
  - `SharedMmioPointer::ptr`
  - `UniqueMmioPointer::child`
  - `UniqueMmioPointer::get`
  - `UniqueMmioPointer::new`
  - `UniqueMmioPointer::ptr_mut`
  - `UniqueMmioPointer::ptr_nonnull`
- Fixed `field!` and `field_shared!` to allow getting unsized fields (e.g. slices) of structs.
- Added `UniqueMmioPointer::reborrow`.

## 0.2.2

### Bugfixes

- Implemented `KnownLayout` for `ReadPureWrite`. This was missed accidentally before.

## 0.2.1

### New features

- Added `get` method to `UniqueMmioPointer<[T; N]>` and `SharedMmioPointer<[T; N]>`.

## 0.2.0

### Breaking changes

- Renamed `OwnedMmioPointer` to `UniqueMmioPointer`.

### New features

- Added `SharedMmioPointer` for an MMIO pointer that is not necessarily unique. Unlike a
  `UniqueMmioPointer`, a `SharedMmioPointer` can be cloned. `UniqueMmioPointer` derefs to
  `SharedMmioPointer` and can also be converted to it.
- Added `get` and `split` methods on `UniqueMmioPointer<[T]>` and `UniqueMmioPointer<[T; _]>`
  respectively, to go from a pointer to a slice or field to pointers to the individual elements.
- Added `field!` and `field_shared!` macros to go from a pointer to a struct to a pointer to an
  individual field.
- Added `write_unsafe` and `read_unsafe` methods on `UniqueMmioPointer` and `SharedMmioPointer`.
  These call `write_volatile` and `read_volatile` on most platforms, but on aarch64 are implemented
  with inline assembly instead to work around
  [a bug with how volatile writes and reads are implemented](https://github.com/rust-lang/rust/issues/131894).
- Added wrapper types `ReadOnly`, `ReadPure`, `WriteOnly`, `ReadWrite` and `ReadPureWrite` to
  indicate whether a field can safely be written or read (with or without side-effects). Added safe
  `write` and `read` methods on `UniqueMmioPointer` or `SharedMmioPointer` for these.

## 0.1.0

Initial release.
