#![doc = include_str!("../README.md")]

/// EDID base block, video input and descriptor types.
pub mod base;
/// CTA-861 extension data and HDMI vendor-specific capabilities.
pub mod cta861;
/// Read-only DisplayID extension and data block views.
pub mod displayid;

mod edid;
mod error;
mod utils;

pub use edid::{DisplayIdentity, Edid, ExtensionBlock, Product};
pub use error::EdidError;
