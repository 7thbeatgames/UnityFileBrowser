mod platform;
pub use platform::{Filter, OpenOptions, Platform, SaveOptions, create as create_platform};

mod opener;
pub use opener::reveal;

mod error;
pub use error::*;
