mod cursor;
mod error;
mod parser;

pub use error::{Result, Error};
use sourdough_syntax::ast::Program;
use sourdough_syntax::token::Token;
use crate::parser::Parser;

pub fn parse(tokens: &[Token]) -> Result<Program> {
    Parser::new(tokens).parse()
}
