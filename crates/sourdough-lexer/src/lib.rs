mod token;
mod cursor;
mod error;
mod lexer;

pub use error::{Result, Error};
use sourdough_syntax::token::Token;
use crate::lexer::Lexer;

pub fn lex(input: &str) -> Result<Vec<Token>> {
    Lexer::new(input).lex()
}
