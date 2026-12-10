use core::{ffi, ptr};

use crate::arch::SysRaw;
use crate::fd::FromRawFd;
use crate::sys::{ErrCode, Error};

/// Perform a syscall.
///
/// This is simple, function like macro, where the 1st argument is the syscall identifier, and the
/// rest is the syscall arguments.
///
/// Returns [`Result<impl SysOk, Error>`][Error]
macro_rules! call {
    ($nr:ident $($tt:tt)*) => {
        crate::sys::systores::<_, crate::arch::$nr>(crate::arch::call!($nr $($tt)*))
    };
}

/// Perform a readonly syscall.
///
/// This is simple, function like macro, where the 1st argument is the syscall identifier, and the
/// rest is the syscall arguments.
///
/// In contrast with [`call!`], this syscall should not mutate userspace memory.
///
/// Returns [`Result<impl SysOk, Error>`][Error]
macro_rules! call_rd {
    ($nr:ident $($tt:tt)*) => {
        crate::sys::systores::<_, crate::arch::$nr>(crate::arch::call_rd!($nr $($tt)*))
    };
}

pub(crate) use call;
pub(crate) use call_rd;

/// Convert [`SysRaw`] from syscall to `Result`.
pub(crate) fn systores<T: SysOk, Id>(raw: SysRaw) -> Result<T, Error<Id>> {
    if raw >= 0 {
        Ok(T::from_raw(raw.cast_unsigned()))
    } else {
        // SAFETY: `raw < 0`
        Err(unsafe { ErrCode::new(raw as i16).into() })
    }
}

/// Convert `*mut c_void` from syscall to `Result`.
pub(crate) fn ptrtores<Id>(ptr: *mut ffi::c_void) -> Result<ptr::NonNull<ffi::c_void>, Error<Id>> {
    let raw = ptr.addr().cast_signed();
    if raw >= 0 {
        // SAFETY: syscall that returns pointer, never returns null ptr
        Ok(unsafe { ptr::NonNull::new_unchecked(ptr) })
    } else {
        // SAFETY: `raw < 0`
        Err(unsafe { ErrCode::new(raw as i16).into() })
    }
}

// ===== SysOk =====

/// Unsigned [`SysRaw`].
pub(crate) type SysOkVal = ffi::c_ulong;

/// Systemcall number.
pub(crate) trait SysOk {
    fn from_raw(raw: SysOkVal) -> Self;
}

impl SysOk for () {
    #[inline]
    fn from_raw(_: SysOkVal) {}
}

impl SysOk for u64 {
    #[inline]
    fn from_raw(raw: SysOkVal) -> Self {
        raw
    }
}

impl SysOk for i64 {
    #[inline]
    fn from_raw(raw: SysOkVal) -> Self {
        raw.cast_signed()
    }
}

impl SysOk for usize {
    #[inline]
    fn from_raw(raw: SysOkVal) -> Self {
        raw as usize
    }
}

impl<T: FromRawFd> SysOk for T {
    #[inline]
    fn from_raw(raw: SysOkVal) -> Self {
        unsafe { T::from_raw_fd((raw as u32).cast_signed()) }
    }
}
