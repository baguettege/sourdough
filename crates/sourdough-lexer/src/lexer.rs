use crate::cursor::Cursor;
use crate::{Result, Error, token};
use sourdough_syntax::token::Token;

pub(crate) struct Lexer<'a> {
    cursor: Cursor<'a>,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self { cursor: Cursor::new(input) }
    }

    pub(crate) fn lex(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        loop {
            self.cursor.advance_while(char::is_whitespace);
            if self.cursor.is_at_end() { break; }
            tokens.push(self.scan_token()?);
        }

        Ok(tokens)
    }
}

impl Lexer<'_> {
    fn expect(&mut self, c: char) -> Result<()> {
        match self.cursor.advance() {
            Some(ch) if ch == c => Ok(()),
            Some(ch) => Err(Error::UnexpectedChar(ch)),
            None => Err(Error::UnexpectedEof),
        }
    }

    fn scan_token(&mut self) -> Result<Token> {
        match self.cursor.peek().ok_or(Error::UnexpectedEof)? {
            c if c.is_ascii_digit() => self.scan_number(),
            '"' => self.scan_string(),
            c if c.is_ascii_alphanumeric() => Ok(self.scan_ident()),
            c => token::punct(c)
                .map(|t| { self.cursor.advance(); t })
                .or_else(|| token::op(&mut self.cursor))
                .ok_or(Error::UnexpectedChar(c))
        }
    }

    fn scan_number(&mut self) -> Result<Token> {
        let s = self.cursor
            .advance_while(|c| c.is_ascii_digit() || c == '.');
        s.parse::<f64>()
            .map(Token::Number)
            .map_err(|_| Error::InvalidNumber(s.to_string()))
    }

    fn scan_string(&mut self) -> Result<Token> {
        self.expect('"')?;
        let s = self.cursor
            .advance_while(|c| c != '"')
            .to_string();
        self.expect('"')?;
        Ok(Token::String(s))
    }

    fn scan_ident(&mut self) -> Token {
        let s = self.cursor
            .advance_while(|c| c.is_ascii_alphanumeric() || c == '_');
        token::keyword(s)
            .unwrap_or_else(|| Token::Ident(s.to_string()))
    }
}
