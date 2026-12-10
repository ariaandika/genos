use core::marker::PhantomData;
use core::{error, fmt, marker};

use crate::arch::{SysEntry, SysId};
use crate::sys::{self, ErrCode};

// ===== Error =====

/// System call [`Error`][error::Error] implementation.
pub struct Error<Id> {
    code: ErrCode,
    _id: PhantomData<Id>,
}

impl<Id> Error<Id> {
    /// Returns the syscall name.
    #[inline]
    pub const fn syscall_name(&self) -> &'static str
    where
        Id: SysId,
    {
        Id::NAME
    }

    /// Returns the [`ErrCode`].
    #[inline]
    pub const fn code(&self) -> ErrCode {
        self.code
    }
}

impl<Id: SysId> error::Error for Error<Id> {}

impl<Id: SysId> fmt::Display for Error<Id> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        display_syserr(Id::NAME, self.code, f)
    }
}

impl<Id: SysId> fmt::Debug for Error<Id> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Error")
            .field("code", &self.code)
            .field("syscall", &Id::NAME)
            .finish()
    }
}

impl<Id> From<ErrCode> for Error<Id> {
    #[inline]
    fn from(code: ErrCode) -> Self {
        Self { code, _id: PhantomData }
    }
}

// ===== SysError =====

/// Syscall error.
///
/// This implements `From<sys::Error<Id>>`, thus can be used in function that perform multiple
/// syscalls and use `?` to capture multiple syscall error types.
#[derive(Clone)]
pub struct SysError {
    code: ErrCode,
    entry: SysEntry,
}

impl SysError {
    /// Returns the systemcall name.
    #[inline]
    pub const fn syscall_name(&self) -> &'static str {
        self.entry.name()
    }

    /// Returns the [`ErrCode`].
    #[inline]
    pub const fn code(&self) -> ErrCode {
        self.code
    }
}

impl<Id> From<sys::Error<Id>> for SysError
where
    SysEntry: From<marker::PhantomData<Id>>,
{
    #[inline]
    fn from(value: sys::Error<Id>) -> Self {
        Self { code: value.code(), entry: marker::PhantomData.into() }
    }
}

impl error::Error for SysError {}

impl fmt::Display for SysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        display_syserr(self.entry.name(), self.code, f)
    }
}

impl fmt::Debug for SysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SysError")
            .field("code", &self.code)
            .field("syscall", &self.entry.name())
            .finish()
    }
}

fn display_syserr(sysname: &str, code: ErrCode, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    use fmt::Display;
    let code = fmt::from_fn(move |f| match code.name() {
        Some(name) => name.fmt(f),
        None => code.neg_code().fmt(f),
    });
    write!(f, "`{sysname}` returns `{code}`")
}
