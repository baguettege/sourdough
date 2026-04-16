use sourdough_syntax::ast::{BinOp, Binary, Call, Expr, Ident, Literal, LiteralKind, UnOp, Unary};
use sourdough_syntax::token::Token;
use crate::parser::Parser;
use crate::{Error, Result};

impl Parser<'_> {
    pub(super) fn parse_expr(&mut self) -> Result<Expr> {
        let lhs = self.parse_operand()?;
        self.parse_expr_inner(lhs, precedence::MIN)
    }

    fn parse_expr_inner(&mut self, mut lhs: Expr, min_precedence: u32) -> Result<Expr> {
        while let Some(op) = self.peek_binop() {
            let op_precedence = precedence::of(op);
            if op_precedence < min_precedence { break; }
            self.cursor.advance();

            let rhs = self.parse_operand()?;
            let rhs = self.parse_expr_inner(rhs, op_precedence + 1)?;

            lhs = Binary::new(Box::new(lhs), op, Box::new(rhs)).into();
        }

        Ok(lhs)
    }

    fn parse_operand(&mut self) -> Result<Expr> {
        let expr = match self.peek_unop() {
            None => self.parse_primary()?,
            Some(op) => {
                self.cursor.advance();
                let expr = self.parse_operand()?;
                Unary::new(op, Box::new(expr)).into()
            },
        };

        self.parse_postfix(expr)
    }
}

impl Parser<'_> {

    fn parse_postfix(&mut self, mut expr: Expr) -> Result<Expr> {
        loop {
            expr = match self.cursor.peek() {
                Some(Token::LParen) => self.parse_call(expr)?.into(),
                _ => break,
            };
        }
        Ok(expr)
    }

    fn parse_call(&mut self, callee: Expr) -> Result<Call> {
        self.expect(Token::LParen)?;
        let args = match self.cursor.peek() {
            Some(Token::RParen) => Vec::new(),
            _ => self.parse_comma_separated(Self::parse_expr)?
        };
        self.expect(Token::RParen)?;

        Ok(Call::new(Box::new(callee), args))
    }
}

impl Parser<'_> {
    fn parse_primary(&mut self) -> Result<Expr> {
        match self.cursor.peek().ok_or(Error::UnexpectedEof)? {
            Token::LParen => self.parse_grouped(),
            Token::Number(_) | Token::Boolean(_) | Token::String(_) =>
                self.parse_literal().map(Into::into),
            Token::Ident(_) => self.parse_ident_expr().map(Into::into),
            token => Err(Error::UnexpectedToken(token.clone())),
        }
    }

    fn parse_grouped(&mut self) -> Result<Expr> {
        self.expect(Token::LParen)?;
        let expr = self.parse_expr()?;
        self.expect(Token::RParen)?;
        Ok(expr.into())
    }

    fn parse_literal(&mut self) -> Result<Literal> {
        let kind = match self.cursor.advance().ok_or(Error::UnexpectedEof)? {
            Token::Number(v) => LiteralKind::Number(*v),
            Token::Boolean(v) => LiteralKind::Boolean(*v),
            Token::String(v) => LiteralKind::String(v.clone()),
            token => return Err(Error::UnexpectedToken(token.clone())),
        };

        Ok(Literal::new(kind))
    }

    fn parse_ident_expr(&mut self) -> Result<Ident> {
        Ok(Ident::new(self.parse_ident()?))
    }
}

impl Parser<'_> {
    fn peek_binop(&self) -> Option<BinOp> {
        let op = match self.cursor.peek()? {
            Token::Star => BinOp::Mul,
            Token::Slash => BinOp::Div,
            Token::Percent => BinOp::Mod,

            Token::Plus => BinOp::Add,
            Token::Minus => BinOp::Sub,

            Token::Lt => BinOp::Lt,
            Token::Le => BinOp::Le,
            Token::Gt => BinOp::Gt,
            Token::Ge => BinOp::Ge,

            Token::EqEq => BinOp::Eq,
            Token::Ne => BinOp::Ne,

            Token::And => BinOp::And,

            Token::Or => BinOp::Or,

            _ => return None,
        };
        Some(op)
    }

    fn peek_unop(&self) -> Option<UnOp> {
        let op = match self.cursor.peek()? {
            Token::Bang => UnOp::Not,
            Token::Minus => UnOp::Neg,

            _ => return None,
        };
        Some(op)
    }
}

mod precedence {
    use sourdough_syntax::ast::BinOp;

    pub(super) const MIN: u32 = 0;

    pub(super) fn of(op: BinOp) -> u32 {
        match op {
            BinOp::Mul | BinOp::Div | BinOp::Mod => 6,
            BinOp::Add | BinOp::Sub => 5,
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 4,
            BinOp::Eq | BinOp::Ne => 3,
            BinOp::And => 2,
            BinOp::Or => 1,
        }
    }
}
