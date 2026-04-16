use crate::parser::Parser;
use crate::{Error, Result};
use sourdough_syntax::ast::{Assign, ExprStmt, FnDef, If, Let, Return, Stmt, While};
use sourdough_syntax::token::Token;

impl Parser<'_> {
    pub(super) fn parse_stmt(&mut self) -> Result<Stmt> {
        match self.cursor.peek().ok_or(Error::UnexpectedEof)? {
            Token::Fn => self.parse_fn_def().map(Into::into),
            Token::Let => self.parse_let().map(Into::into),
            Token::If => self.parse_if().map(Into::into),
            Token::While => self.parse_while().map(Into::into),
            Token::Return => self.parse_return().map(Into::into),
            _ => self.parse_expr_stmt_or_assign(),
        }
    }

    fn parse_fn_def(&mut self) -> Result<FnDef> {
        self.expect(Token::Fn)?;
        let ident = self.parse_ident()?;

        self.expect(Token::LParen)?;
        let params = match self.cursor.peek() {
            Some(Token::RParen) => Vec::new(),
            _ => self.parse_comma_separated(Self::parse_ident)?
        };
        self.expect(Token::RParen)?;

        let body = self.parse_block()?;
        Ok(FnDef::new(ident, params, body))
    }

    fn parse_let(&mut self) -> Result<Let> {
        self.expect(Token::Let)?;
        let ident = self.parse_ident()?;
        self.expect(Token::Eq)?;
        let init = self.parse_expr()?;
        self.expect(Token::Semicolon)?;
        Ok(Let::new(ident, init))
    }

    fn parse_if(&mut self) -> Result<If> {
        self.expect(Token::If)?;
        let cond = self.parse_expr()?;

        let then_body = self.parse_block()?;
        let else_body = if self.cursor.match_next(Token::Else) {
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(If::new(cond, then_body, else_body))
    }

    fn parse_while(&mut self) -> Result<While> {
        self.expect(Token::While)?;
        let cond = self.parse_expr()?;
        let body = self.parse_block()?;
        Ok(While::new(cond, body))
    }

    fn parse_return(&mut self) -> Result<Return> {
        self.expect(Token::Return)?;
        let value = self.parse_expr()?;
        self.expect(Token::Semicolon)?;
        Ok(Return::new(value))
    }

    fn parse_expr_stmt_or_assign(&mut self) -> Result<Stmt> {
        let expr = self.parse_expr()?;
        if self.cursor.match_next(Token::Eq) {
            let value = self.parse_expr()?;
            self.expect(Token::Semicolon)?;
            Ok(Assign::new(expr, value).into())
        } else {
            self.expect(Token::Semicolon)?;
            Ok(ExprStmt::new(expr).into())
        }
    }
}
