use std::{fmt::Debug, path::PathBuf};

#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod platform_impl;

pub(crate) struct CommonOptions<'a> {
    pub title: &'a Option<String>,
    pub initial_path: &'a Option<PathBuf>,
    pub filters: &'a Option<Vec<Filter>>,
    pub can_create_directories: bool,
}

#[derive(Debug)]
pub struct Filter {
    pub name: String,
    pub ext: Vec<String>,
}

#[derive(Debug, Default)]
pub struct OpenOptions {
    pub title: Option<String>,
    pub filename: Option<String>,
    pub initial_path: Option<PathBuf>,
    pub filters: Option<Vec<Filter>>,
    pub directory: bool,
    pub can_create_directories: bool,
}

#[derive(Debug, Default)]
pub struct SaveOptions {
    pub title: Option<String>,
    pub filename: Option<String>,
    pub initial_path: Option<PathBuf>,
    pub filters: Option<Vec<Filter>>,
    pub can_create_directories: bool,
}

pub fn create() -> impl Platform {
    platform_impl::create()
}

pub trait Platform: Debug {
    fn open(&self, open: &OpenOptions) -> crate::Result<Option<PathBuf>>;
    fn open_multi(&self, open: &OpenOptions) -> crate::Result<Option<Vec<PathBuf>>>;

    fn save(&self, save: &SaveOptions) -> crate::Result<Option<PathBuf>>;
}
