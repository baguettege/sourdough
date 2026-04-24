mod cursor;
mod error;
mod parser;

use crate::parser::Parser;
pub use error::{Error, Result};
use sourdough_syntax::ast::Program;
use sourdough_syntax::token::Token;

pub fn parse(tokens: &[Token]) -> Result<Program> {
    Parser::new(tokens).parse()
}
