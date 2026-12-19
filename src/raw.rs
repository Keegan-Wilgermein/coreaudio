//! Conversions between this crate's types and CoreAudio's C structures
//!
//! These are private traits instead of `From`, because an `impl From` is always
//! public
//! The C structures come from the `objc2` crates, so a breaking release of one
//! of those would be a breaking change here too

#![forbid(unsafe_code)]

/// Makes a value from the C structure it stands for
pub(crate) trait FromRaw<R>: Sized {
    fn from_raw(raw: R) -> Self;
}

/// Makes the C structure that a value stands for
pub(crate) trait IntoRaw<R> {
    fn into_raw(self) -> R;
}

// Plain numbers are their own C type
impl<T> FromRaw<T> for T {
    fn from_raw(raw: T) -> Self {
        raw
    }
}

impl<T> IntoRaw<T> for T {
    fn into_raw(self) -> T {
        self
    }
}
