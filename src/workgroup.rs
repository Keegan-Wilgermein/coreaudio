//! OS workgroups: threads the system schedules together against one deadline

#![allow(unsafe_code)]

// ---- Imports ------------
use crate::errors::{CoreAudioError, ErrorKind};
use std::{
    ffi::{c_int, c_void},
    ptr::NonNull,
};

// ---- External functions ------------

/// What `os_workgroup_join` fills in, for `os_workgroup_leave` to take back
#[repr(C)]
struct JoinToken {
    sig: u32,
    opaque: [u8; 36],
}

unsafe extern "C" {
    fn os_retain(object: *mut c_void) -> *mut c_void;
    fn os_release(object: *mut c_void);
    fn os_workgroup_join(workgroup: *mut c_void, token: *mut JoinToken) -> c_int;
    fn os_workgroup_leave(workgroup: *mut c_void, token: *mut JoinToken);
}

// ---- Structs ------------

/// The OS workgroup a device's or unit's I/O thread belongs to
///
/// Threads that help with rendering should [`join`](Self::join) it, so the
/// system knows to finish them by the same deadline as the I/O thread
///
/// Read it from
/// [`DEVICE_IO_THREAD_OS_WORKGROUP`](crate::DEVICE_IO_THREAD_OS_WORKGROUP) or
/// [`OUTPUT_UNIT_OS_WORKGROUP`](crate::OUTPUT_UNIT_OS_WORKGROUP)
#[derive(Debug, PartialEq, Eq)]
pub struct OSWorkgroup(NonNull<c_void>);

// Workgroups are reference counted atomically and made to be shared between
// threads
unsafe impl Send for OSWorkgroup {}
unsafe impl Sync for OSWorkgroup {}

impl Clone for OSWorkgroup {
    fn clone(&self) -> Self {
        unsafe { os_retain(self.0.as_ptr()) };
        Self(self.0)
    }
}

impl Drop for OSWorkgroup {
    fn drop(&mut self) {
        unsafe { os_release(self.0.as_ptr()) };
    }
}

/// Leaves the workgroup when dropped, even if the work panics
struct Membership<'a> {
    workgroup: &'a OSWorkgroup,
    token: JoinToken,
}

impl Drop for Membership<'_> {
    fn drop(&mut self) {
        unsafe { os_workgroup_leave(self.workgroup.0.as_ptr(), &mut self.token) };
    }
}

impl OSWorkgroup {
    /// Takes over a reference to a workgroup
    ///
    /// # Safety
    /// `workgroup` must be a valid `os_workgroup_t`, and the caller gives up
    /// its reference to it
    pub(crate) unsafe fn from_owned(workgroup: NonNull<c_void>) -> Self {
        Self(workgroup)
    }

    /// The `os_workgroup_t`, which stays valid for as long as `self` does
    pub fn as_ptr(&self) -> *mut c_void {
        self.0.as_ptr()
    }

    /// Runs `work` on this thread as a member of the workgroup, and leaves it
    /// again afterwards
    ///
    /// Joining is safe to do in real time
    /// Put a thread's whole loop inside `work` rather than joining every cycle
    ///
    /// Returns [`ErrorKind::WorkgroupJoin`] if the thread is already in a
    /// workgroup this one can't be used with, or the workgroup was cancelled
    pub fn join<T>(&self, work: impl FnOnce() -> T) -> Result<T, CoreAudioError> {
        let mut token = JoinToken {
            sig: 0,
            opaque: [0; 36],
        };

        if unsafe { os_workgroup_join(self.0.as_ptr(), &mut token) } != 0 {
            return Err(CoreAudioError::from_error_kind(ErrorKind::WorkgroupJoin));
        }

        let _membership = Membership {
            workgroup: self,
            token,
        };
        Ok(work())
    }
}
