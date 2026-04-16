use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Nil,
    Number(f64),
    Boolean(bool),
    String(String),

    Ident(String),

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,

    EqEq,

    Bang,
    And,
    Or,

    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Semicolon,

    Let,
    If,
    Else,
    While,
    Fn,
    Return,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Nil => write!(f, "nil"),
            Token::Number(v) => write!(f, "{v}"),
            Token::Boolean(v) => write!(f, "{v}"),
            Token::String(v) => write!(f, "\"{v}\""),
            Token::Ident(v) => write!(f, "{v}"),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Eq => write!(f, "="),
            Token::Ne => write!(f, "!="),
            Token::Lt => write!(f, "<"),
            Token::Le => write!(f, "<="),
            Token::Gt => write!(f, ">"),
            Token::Ge => write!(f, ">="),
            Token::EqEq => write!(f, "=="),
            Token::Bang => write!(f, "!"),
            Token::And => write!(f, "and"),
            Token::Or => write!(f, "or"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::Comma => write!(f, ","),
            Token::Semicolon => write!(f, ";"),
            Token::Let => write!(f, "let"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::While => write!(f, "while"),
            Token::Fn => write!(f, "fn"),
            Token::Return => write!(f, "return"),
        }
    }
}
