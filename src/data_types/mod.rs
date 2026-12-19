//! Audio data types used throughout the crate
//!
//! This module defines enums and structs that map CoreAudio's C types to
//! idiomatic Rust equivalents
//! Most types implement `From`/`Into` conversions to and from their underlying
//! C representations

#![forbid(unsafe_code)]

/// Defines an enum that stands for a CoreAudio integer, with conversions both
/// ways and an `Unknown` variant for values this crate doesn't name
macro_rules! raw_enum {
    (
        $(#[$meta:meta])*
        $name:ident: $raw:ty {
            $($(#[$variant_meta:meta])* $variant:ident = $value:expr,)*
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $($(#[$variant_meta])* $variant,)*
            /// A value this crate doesn't know
            /// Holds the raw CoreAudio value
            Unknown($raw),
        }

        impl From<$raw> for $name {
            fn from(value: $raw) -> Self {
                match value {
                    $(value if value == $value => Self::$variant,)*
                    other => Self::Unknown(other),
                }
            }
        }

        impl From<$name> for $raw {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => $value,)*
                    $name::Unknown(other) => other,
                }
            }
        }
    };
}

mod channel_layout;
mod custom;
mod device;
mod hardware;
mod ranges;
mod scope;
mod stream_format;
mod time_format;
#[cfg(feature = "audio-units")]
mod unit;
#[cfg(feature = "audio-units")]
mod unit_enums;

pub use channel_layout::*;
pub use custom::*;
pub use device::*;
pub use hardware::*;
pub use ranges::*;
pub use scope::*;
pub use stream_format::*;
pub use time_format::*;
#[cfg(feature = "audio-units")]
pub use unit::*;
#[cfg(feature = "audio-units")]
pub use unit_enums::*;
