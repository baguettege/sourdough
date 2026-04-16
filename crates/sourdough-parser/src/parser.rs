mod stmt;
mod expr;
mod grammar;

use sourdough_syntax::ast::Program;
use sourdough_syntax::token::Token;
use crate::cursor::Cursor;
use crate::Result;

pub(crate) struct Parser<'a> {
    cursor: Cursor<'a>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(tokens: &'a [Token]) -> Self {
        Self { cursor: Cursor::new(tokens) }
    }

    pub(crate) fn parse(mut self) -> Result<Program> {
        let mut program: Program = Vec::new();
        while !self.cursor.is_at_end() {
            program.push(self.parse_stmt()?);
        }

        Ok(program)
    }
}
