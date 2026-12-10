//! System calls primitives.
pub(crate) use crate::arch;
pub(crate) use cvt::{call, call_rd, systores, ptrtores};

pub use code::ErrCode;
pub use error::{Error, SysError};

mod code;
mod error;

pub(crate) mod cvt;

// ===== misc =====

pub(crate) fn optmut<T>(opt: Option<&mut T>) -> *mut T {
    // this will generate to just a `mov`
    opt.map_or(core::ptr::null_mut(), |e| e as *mut _)
}
