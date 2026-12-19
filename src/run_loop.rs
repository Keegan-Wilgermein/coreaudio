//! Run loops, which CoreAudio can deliver its notifications on

#![allow(unsafe_code)]

// ---- Imports ------------
use core_foundation::{
    base::TCFType,
    runloop::{CFRunLoop, CFRunLoopRef},
};
use std::{ffi::c_void, ptr::NonNull};

// ---- Structs ------------

/// A CoreFoundation run loop, for
/// [`SYSTEM_RUN_LOOP`](crate::SYSTEM_RUN_LOOP)
#[derive(Clone, Debug, PartialEq)]
pub struct RunLoop(CFRunLoop);

impl RunLoop {
    /// The run loop of the thread this is called on
    pub fn current() -> Self {
        Self(CFRunLoop::get_current())
    }

    /// The run loop of the main thread
    pub fn main() -> Self {
        Self(CFRunLoop::get_main())
    }

    /// The `CFRunLoopRef`, which stays valid for as long as `self` does
    pub fn as_ptr(&self) -> *mut c_void {
        self.0.as_concrete_TypeRef() as *mut c_void
    }

    /// Takes a reference of its own to a run loop
    ///
    /// # Safety
    /// `run_loop` must be a valid `CFRunLoopRef`
    pub(crate) unsafe fn retain(run_loop: NonNull<c_void>) -> Self {
        Self(unsafe { CFRunLoop::wrap_under_get_rule(run_loop.as_ptr() as CFRunLoopRef) })
    }
}
