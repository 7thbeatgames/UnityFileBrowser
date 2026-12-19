use std::{fmt::Debug, path::PathBuf};

#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod platform_impl;

pub(crate) struct CommonOptions {
    pub title: Option<String>,
    pub initial_path: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct OpenFile {
    pub title: Option<String>,
    pub filename: Option<String>,
    pub initial_path: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct SaveFile {
    pub title: Option<String>,
    pub filename: Option<String>,
    pub initial_path: Option<PathBuf>,
}

pub fn create() -> impl Platform {
    platform_impl::create()
}

pub trait Platform: Debug {
    fn open(&self, open: OpenFile) -> crate::Result<Option<PathBuf>>;
    fn open_multi(&self, open: OpenFile) -> crate::Result<Option<Vec<PathBuf>>>;

    fn save(&self, save: SaveFile) -> crate::Result<Option<PathBuf>>;
}
