// Copyright 2025 The safe-mmio Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

use self::private::Sealed;
use core::{
    fmt::{self, Debug, Formatter},
    ptr::slice_from_raw_parts_mut,
};

/// The physical instance of some device's MMIO space. This conveys exclusive ownership of the
/// device.
///
/// # Example
///
/// Suppose that your system has a function `map_device` which maps the device at the given physical
/// address with the given size in bytes into the page table with the appropriate attributes, and
/// returns the new virtual address as a pointer. You can use this to implement a safe function to
/// convert a `PhysicalInstance` to a `UniqueMmioPointer`:
///
/// ```
/// use core::ptr::NonNull;
/// use safe_mmio::{PhysicalInstance, Pointee, UniqueMmioPointer};
///
/// /// Maps the given physical base address and size as contiguous device memory, returning the
/// /// virtual base address.
/// fn map_device(pa: usize, size: usize) -> *mut () {
///     todo!("Implement this with your page table library");
/// }
///
/// /// Takes ownership of the given physical instance, maps the device registers into the
/// /// pagetable, and returns a safe pointer to its virtual address.
/// fn take_device<T: Pointee + ?Sized>(
///     physical: PhysicalInstance<T>
/// ) -> UniqueMmioPointer<'static, T> {
///     let pointer = NonNull::new(T::from_raw_parts_mut(
///         map_device(physical.pa(), physical.size_of_val()),
///         physical.metadata(),
///     ))
///     .unwrap();
///     // SAFETY: The PhysicalInstance we took conveys exclusive ownership of the device registers,
///     // and we just mapped it as device memory.
///     unsafe { UniqueMmioPointer::new(pointer) }
/// }
/// ```
///
/// Note that this works even if `T` is a slice; the `PhysicalInstance::metadata` method in this
/// case returns the length of the slice.
pub struct PhysicalInstance<T: Pointee + ?Sized> {
    pa: usize,
    metadata: T::Metadata,
}

impl<T> Debug for PhysicalInstance<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.debug_struct("PhysicalInstance")
            .field("pa", &self.pa)
            .field("size", &size_of::<T>())
            .field("metadata", &self.metadata)
            .finish()
    }
}

impl<T: Pointee + ?Sized> PhysicalInstance<T> {
    /// Constructs a new physical instance for a possibly unsized type, taking ownership of the
    /// device registers at the given physical address.
    ///
    /// # Safety
    ///
    /// This must refer to the physical address of a real set of device registers of type `T`, and
    /// there must only ever be a single `PhysicalInstance` created for those device registers. If
    /// `T` is a slice then `metadata` must be the number of contiguous device registers of which
    /// ownership should be taken.
    pub const unsafe fn new_with_metadata(pa: usize, metadata: T::Metadata) -> Self {
        Self { pa, metadata }
    }

    /// Returns the physical base address of the device's registers.
    pub const fn pa(&self) -> usize {
        self.pa
    }

    /// Returns the metadata needed to construct a pointer to the device's registers.
    pub const fn metadata(&self) -> T::Metadata {
        self.metadata
    }

    /// Returns the total size in bytes of the device registers.
    ///
    /// If `T` is `Sized` then this is just `size_of::<T>()`; if `T` is a slice then it is
    /// multiplied by the length of the slice.
    pub fn size_of_val(&self) -> usize {
        T::size_of_val(self.metadata)
    }
}

impl<T> PhysicalInstance<T> {
    /// Constructs a new physical instance for a sized type, taking ownership of the device
    /// registers at the given physical address.
    ///
    /// # Safety
    ///
    /// This must refer to the physical address of a real set of device registers of type `T`, and
    /// there must only ever be a single `PhysicalInstance` created for those device registers.
    /// A `UniqueMmioPointer` to the device's virtual address must not exist when this is created,
    /// and one not later be created without dropping or exclusively borrowing this
    /// `PhysicalInstance`.
    pub const unsafe fn new(pa: usize) -> Self {
        Self { pa, metadata: () }
    }
}

// TODO: Use core::ptr::Pointee once it is stable.
/// Provides the pointer metadata of a pointed-to type.
///
/// This is based on the unstable [`core::ptr::Pointee`] trait and will be replaced by it once it is
/// stable. Unlike that trait it only supports sized types and slices, not trait objects.
pub trait Pointee: Sealed {
    /// The type of metadata for pointers to this type.
    ///
    /// This is `()` for sized types, and `usize` for slices.
    type Metadata: Copy + Clone + Debug + Send + Sync;

    /// Returns the metadata of the given pointer.
    ///
    /// For a slice this is the length.
    fn metadata(pointer: *mut Self) -> Self::Metadata;

    /// Constructs a pointer to this type from the given thin pointer and metadata.
    fn from_raw_parts_mut(pointer: *mut (), metadata: Self::Metadata) -> *mut Self;

    /// Returns the total size in bytes of a value with the given metadata.
    fn size_of_val(metadata: Self::Metadata) -> usize;
}

impl<T> Sealed for T {}

impl<T> Pointee for T {
    type Metadata = ();

    fn metadata(_pointer: *mut Self) {}

    fn from_raw_parts_mut(pointer: *mut (), _metadata: ()) -> *mut Self {
        pointer.cast()
    }

    fn size_of_val(_metadata: ()) -> usize {
        size_of::<T>()
    }
}

impl<T> Sealed for [T] {}

impl<T> Pointee for [T] {
    type Metadata = usize;

    fn metadata(pointer: *mut Self) -> usize {
        pointer.len()
    }

    fn from_raw_parts_mut(pointer: *mut (), length: usize) -> *mut Self {
        slice_from_raw_parts_mut(pointer.cast::<T>(), length)
    }

    fn size_of_val(length: usize) -> usize {
        size_of::<T>() * length
    }
}

mod private {
    pub trait Sealed {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{UniqueMmioPointer, fields::ReadPureWrite};
    use core::ptr::{NonNull, with_exposed_provenance_mut};

    /// Creates a physical instance for a fake set of device registers.
    ///
    /// # Safety
    ///
    /// The pointer must point to a valid instance of T which remains valid and is not otherwise
    /// accessed for as long as the returned `PhysicalInstance` or any `UniqueMmioPointer` created
    /// from it is used.
    unsafe fn make_physical<T: Pointee + ?Sized>(fake: *mut T) -> PhysicalInstance<T> {
        // SAFETY: The called promised that `fake` is valid for as long as the PhysicalInstance will
        // be used.
        unsafe { PhysicalInstance::new_with_metadata(fake.expose_provenance(), T::metadata(fake)) }
    }

    /// Takes ownership of the given physical instance and converts it to a UniqueMmioPointer.
    fn take_physical<'a, T: Pointee + ?Sized>(
        physical: PhysicalInstance<T>,
    ) -> UniqueMmioPointer<'a, T> {
        let pointer = NonNull::new(T::from_raw_parts_mut(
            with_exposed_provenance_mut(physical.pa()),
            physical.metadata(),
        ))
        .unwrap();
        // SAFETY: In these tests the `PhysicalInstance` always represents a fake set of registers
        // at the virtual address.
        unsafe { UniqueMmioPointer::new(pointer) }
    }

    #[test]
    fn physical_to_unique() {
        let mut foo: ReadPureWrite<u64> = ReadPureWrite(42);

        // SAFETY: The pointer is to a fake instance on the stack which outlives the
        // `UniqueMmioPointer` which is created from the `PhysicalInstance`, and there is no other
        // access to it.
        let physical = unsafe { make_physical(&raw mut foo) };
        let unique = take_physical(physical);
        assert_eq!(unique.read(), 42);
    }

    #[test]
    fn physical_array_to_unique() {
        let mut foo: [ReadPureWrite<u64>; 2] = [ReadPureWrite(1), ReadPureWrite(2)];

        // SAFETY: The pointer is to a fake instance on the stack which outlives the
        // `UniqueMmioPointer` which is created from the `PhysicalInstance`, and there is no other
        // access to it.
        let physical = unsafe { make_physical(&raw mut foo) };
        let unique = take_physical(physical);
        assert_eq!(unique.as_shared().get(0).unwrap().read(), 1);
    }

    #[test]
    fn physical_slice_to_unique() {
        let mut foo: [ReadPureWrite<u64>; 2] = [ReadPureWrite(1), ReadPureWrite(2)];

        let raw_slice: *mut [ReadPureWrite<u64>] = &raw mut foo;
        // SAFETY: The pointer is to a fake instance on the stack which outlives the
        // `UniqueMmioPointer` which is created from the `PhysicalInstance`, and there is no other
        // access to it.
        let physical = unsafe { make_physical(raw_slice) };
        let unique = take_physical(physical);
        assert_eq!(unique.as_shared().get(0).unwrap().read(), 1);
    }
}
