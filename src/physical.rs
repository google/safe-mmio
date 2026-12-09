// Copyright 2025 The safe-mmio Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

use core::{
    fmt::{self, Debug, Formatter},
    marker::PhantomData,
};

/// The physical instance of some device's MMIO space.
pub struct PhysicalInstance<T> {
    pa: usize,
    _phantom: PhantomData<T>,
}

impl<T> Debug for PhysicalInstance<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.debug_struct("PhysicalInstance")
            .field("pa", &self.pa)
            .field("size", &size_of::<T>())
            .finish()
    }
}

impl<T> PhysicalInstance<T> {
    /// # Safety
    ///
    /// This must refer to the physical address of a real set of device registers of type `T`, and
    /// there must only ever be a single `PhysicalInstance` created for those device registers.
    pub const unsafe fn new(pa: usize) -> Self {
        Self {
            pa,
            _phantom: PhantomData,
        }
    }

    /// Returns the physical base address of the device's registers.
    pub const fn pa(&self) -> usize {
        self.pa
    }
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
    unsafe fn make_physical<T>(fake: *mut T) -> PhysicalInstance<T> {
        // SAFETY: The called promised that `fake` is valid for as long as the PhysicalInstance will
        // be used.
        unsafe { PhysicalInstance::new(fake.expose_provenance()) }
    }

    /// Takes ownership of the given physical instance and converts it to a UniqueMmioPointer.
    fn take_physical<'a, T>(physical: PhysicalInstance<T>) -> UniqueMmioPointer<'a, T> {
        // SAFETY: In these tests the `PhysicalInstance` always represents a fake set of registers
        // at the virtual address.
        unsafe {
            UniqueMmioPointer::new(
                NonNull::new(with_exposed_provenance_mut(physical.pa())).unwrap(),
            )
        }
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
}
