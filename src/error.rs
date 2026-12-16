//! The one error this crate can raise.

use core::fmt;

/// A channel value that cannot be represented as a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorError {
    /// A channel was `NaN` or infinite.
    NonFinite {
        /// Which channel: `"r"`, `"g"` or `"b"`.
        channel: &'static str,
    },
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorError::NonFinite { channel } => write!(f, "{channel} channel is not finite"),
        }
    }
}

impl std::error::Error for ColorError {}
