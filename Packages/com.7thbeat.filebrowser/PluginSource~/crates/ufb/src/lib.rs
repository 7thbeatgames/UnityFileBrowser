mod platform;
pub use platform::{OpenFile, Platform, SaveFile, create as create_platform};

mod opener;
pub use opener::reveal;

mod error;
pub use error::*;
