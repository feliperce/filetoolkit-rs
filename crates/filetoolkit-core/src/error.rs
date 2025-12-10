use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid parts: {0}")]
    InvalidParts(String),
    #[error("output exists: {0}")]
    OutputExists(std::path::PathBuf),
}
