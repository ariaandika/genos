use core::mem;

// ===== PositiveI32 =====

// nightly

#[cfg(feature = "nightly")]
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PositiveI32(pattern_type!(i32 is 1..));

#[cfg(feature = "nightly")]
const _: () = {
    impl core::marker::StructuralPartialEq for PositiveI32 {}

    impl PartialEq for PositiveI32 {
        #[inline]
        fn eq(&self, other: &Self) -> bool {
            self.get() == other.get()
        }
    }

    impl Eq for PositiveI32 {}
};

// stable

#[cfg(not(feature = "nightly"))]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PositiveI32(i32);

// impl

impl PositiveI32 {
    /// Creates new [`PositiveI32`].
    ///
    /// # Safety
    ///
    /// `value >= 0`
    #[inline]
    pub const unsafe fn new_unchecked(value: i32) -> Self {
        debug_assert!(value >= 0);
        // SAFETY: caller guarantee value is positive
        unsafe { mem::transmute(value) }
    }

    #[inline]
    pub const fn get(self) -> i32 {
        #[cfg(feature = "nightly")]
        // SAFETY: the pattern is subset of `i32`
        unsafe {
            mem::transmute(self.0)
        }

        #[cfg(not(feature = "nightly"))]
        self.0
    }
}

// ===== NegativeI16 =====

// nightly

#[cfg(feature = "nightly")]
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct NegativeI16(pattern_type!(i16 is ..=-1));

#[cfg(feature = "nightly")]
const _: () = {
    impl core::marker::StructuralPartialEq for NegativeI16 {}

    impl PartialEq for NegativeI16 {
        #[inline]
        fn eq(&self, other: &Self) -> bool {
            self.get() == other.get()
        }
    }

    impl Eq for NegativeI16 {}
};

// stable

#[cfg(not(feature = "nightly"))]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct NegativeI16(core::num::NonZeroI16);

// impl

impl NegativeI16 {
    /// Creates new [`NegativeI16`].
    ///
    /// # Safety
    ///
    /// `value < 0`
    #[inline]
    pub const unsafe fn new_unchecked(value: i16) -> Self {
        debug_assert!(value.is_negative());
        // SAFETY: caller guarantee
        unsafe { mem::transmute(value) }
    }

    #[inline]
    pub const fn get(self) -> i16 {
        // SAFETY: the pattern is subset of `i16`
        unsafe { mem::transmute(self.0) }
    }
}
