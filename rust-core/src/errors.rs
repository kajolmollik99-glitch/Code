use thiserror::Error;

#[derive(Error, Debug, uniffi::Error)]
pub enum ArchiveError {
    #[error("I/O error: {message}")]
    Io { message: String },
    #[error("Wrong password: {message}")]
    WrongPassword { message: String },
    #[error("Corrupt archive: {message}")]
    CorruptArchive { message: String },
    #[error("Unsupported format: {message}")]
    UnsupportedFormat { message: String },
    #[error("Operation cancelled: {message}")]
    Cancelled { message: String },
    #[error("Insufficient space: {message}")]
    InsufficientSpace { message: String },
    #[error("Invalid path: {message}")]
    InvalidPath { message: String },
}

impl From<std::io::Error> for ArchiveError {
    fn from(err: std::io::Error) -> Self {
        ArchiveError::Io { message: err.to_string() }
    }
}
