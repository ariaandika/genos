use core::ffi::c_void;
use core::ptr::NonNull;

use crate::arch;

/// Sets the end of the data segment to given value (`brk(2)`).
///
/// Note that this is pure system calls to `brk`, any explanation in `brk(2)` may refer to glibc
/// implementation.
#[inline]
pub fn brk(addr: *mut c_void) -> NonNull<c_void> {
    let ptr = arch::call_rd_to_ptr!(sys_brk, addr);
    // SAFETY: `sys_brk` never returns null
    unsafe { NonNull::new_unchecked(ptr) }
}
