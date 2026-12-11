use core::{ffi, fmt, marker};

use crate::arch;
use crate::num::PositiveI32;

// ===== types =====

/// Raw file descriptors.
pub type RawFd = ffi::c_int;

// ===== BorrowedFd =====

/// A borrowed file descriptor.
///
/// This has a lifetime parameter to tie it to the lifetime of something that owns the file
/// descriptor. For the duration of that lifetime, it is guaranteed that nobody will close the file
/// descriptor.
///
/// This uses `repr(transparent)` and has the representation of a host file descriptor, so it can be
/// used in FFI in places where a file descriptor is passed as an argument, it is not captured or
/// consumed.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct BorrowedFd<'fd> {
    fd: PositiveI32,
    _p: marker::PhantomData<&'fd OwnedFd>,
}

impl BorrowedFd<'_> {
    /// Returns a `BorrowedFd` holding the given raw file descriptor.
    ///
    /// # Safety
    ///
    /// The resource pointed to by `fd` must remain open for the duration of the returned
    /// `BorrowedFd`.
    #[inline]
    pub unsafe fn borrow_raw(fd: RawFd) -> Self {
        debug_assert!(fd >= 0, "safety violated: `BorrowedFd` receive negative fd: {fd}");
        // SAFETY: caller guarantee positive value
        let fd = unsafe { PositiveI32::new_unchecked(fd) };
        Self { fd, _p: marker::PhantomData }
    }

    /// Returns the raw fd integer.
    #[inline]
    pub const fn raw(&self) -> RawFd {
        self.fd.get()
    }
}

impl fmt::Debug for BorrowedFd<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("BorrowedFd").field(&self.raw()).finish()
    }
}

// ===== OwnedFd =====

/// An owned file descriptor.
///
/// This closes the file descriptor on drop. It is guaranteed that nobody else will close the file
/// descriptor.
///
/// This uses `repr(transparent)` and has the representation of a host file descriptor, so it can be
/// used in FFI in places where a file descriptor is passed as a consumed argument or returned as an
/// owned value.
#[repr(transparent)]
pub struct OwnedFd(PositiveI32);

impl OwnedFd {
    pub(super) unsafe fn new_unchecked(fd: i32) -> Self {
        debug_assert!(fd >= 0, "safety violated: `OwnedFd` receive negative fd: {fd}");
        // SAFETY: caller guarantee positive value
        Self(unsafe { PositiveI32::new_unchecked(fd) })
    }

    /// Returns the raw fd integer.
    #[inline]
    pub const fn raw(&self) -> RawFd {
        self.0.get()
    }
}

impl Drop for OwnedFd {
    #[inline]
    fn drop(&mut self) {
        arch::call_rd!(sys_close, self.raw());
    }
}

impl fmt::Debug for OwnedFd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OwnedFd").field(&self.raw()).finish()
    }
}
