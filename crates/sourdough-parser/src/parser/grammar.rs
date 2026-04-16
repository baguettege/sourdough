use sourdough_syntax::ast::Block;
use sourdough_syntax::token::Token;
use crate::parser::Parser;
use crate::{Error, Result};

impl Parser<'_> {
    pub(super) fn expect(&mut self, token: Token) -> Result<()> {
        match self.cursor.advance() {
            Some(tok) if tok == &token => Ok(()),
            Some(tok) => Err(Error::UnexpectedToken(tok.clone())),
            None => Err(Error::UnexpectedEof),
        }
    }

    pub(super) fn parse_block(&mut self) -> Result<Block> {
        self.expect(Token::LBrace)?;
        let mut block: Block = Vec::new();

        loop {
            match self.cursor.peek() {
                Some(Token::RBrace) => break,
                Some(_) => block.push(self.parse_stmt()?),
                None => return Err(Error::UnexpectedEof),
            }
        }

        self.expect(Token::RBrace)?;
        Ok(block)
    }

    pub(super) fn parse_ident(&mut self) -> Result<String> {
        match self.cursor.advance() {
            Some(Token::Ident(s)) => Ok(s.clone()),
            Some(token) => Err(Error::UnexpectedToken(token.clone())),
            None => Err(Error::UnexpectedEof),
        }
    }

    pub(super) fn parse_comma_separated<T, F>(&mut self, mut f: F) -> Result<Vec<T>>
    where
        F: FnMut(&mut Self) -> Result<T>,
    {
        let mut vec = Vec::new();

        vec.push(f(self)?);
        while self.cursor.peek() == Some(&Token::Comma) {
            self.cursor.advance();
            vec.push(f(self)?);
        }

        Ok(vec)
    }
}
