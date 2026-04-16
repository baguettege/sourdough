use sourdough_syntax::token::Token;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("unexpected eof")]
    UnexpectedEof,
    #[error("expected token: {0}")]
    ExpectedToken(Token),
    #[error("unexpected token: {0}")]
    UnexpectedToken(Token),
}

pub type Result<T> = std::result::Result<T, Error>;
