//! Short message creation support.

#[cfg(any(test, feature = "alloc"))]
pub mod owned;

mod errors;
pub use errors::{EncodeError, MultipartError};
