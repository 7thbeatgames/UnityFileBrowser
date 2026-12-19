pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not in main thrad")]
    NotInMainThread,
    #[error("main window not found")]
    MainWindowNotFound,
    #[error("invalid resopnse")]
    InvalidResponse,
    #[error("invalid value")]
    InvalidValue,
}
