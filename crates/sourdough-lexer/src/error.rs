#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("unexpected eof")]
    UnexpectedEof,
    #[error("unexpected char: {0}")]
    UnexpectedChar(char),
    #[error("expected char: {0}")]
    ExpectedChar(char),
    #[error("invalid number: {0}")]
    InvalidNumber(String),
}

pub type Result<T> = std::result::Result<T, Error>;
