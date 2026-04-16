use crate::cursor::Cursor;
use sourdough_syntax::token::Token;

pub(crate) fn keyword(input: &str) -> Option<Token> {
    let token = match input {
        "nil" => Token::Nil,
        "true" => Token::Boolean(true),
        "false" => Token::Boolean(false),
        "and" => Token::And,
        "or" => Token::Or,
        "let" => Token::Let,
        "if" => Token::If,
        "else" => Token::Else,
        "while" => Token::While,
        "fn" => Token::Fn,
        "return" => Token::Return,

        _ => return None,
    };
    Some(token)
}

pub(crate) fn punct(c: char) -> Option<Token> {
    let token = match c {
        '(' => Token::LParen,
        ')' => Token::RParen,
        '{' => Token::LBrace,
        '}' => Token::RBrace,
        ',' => Token::Comma,
        ';' => Token::Semicolon,

        _ => return None,
    };
    Some(token)
}

pub(crate) fn op(cursor: &mut Cursor) -> Option<Token> {
    let (token, n) = match (cursor.peek()?, cursor.peek_ahead(1)) {
        ('+', _) => (Token::Plus, 1),
        ('-', _) => (Token::Minus, 1),
        ('*', _) => (Token::Star, 1),
        ('/', _) => (Token::Slash, 1),
        ('%', _) => (Token::Percent, 1),

        ('=', Some('=')) => (Token::EqEq, 2),
        ('=', _) => (Token::Eq, 1),
        ('!', Some('=')) => (Token::Ne, 2),
        ('!', _) => (Token::Bang, 1),
        ('<', Some('=')) => (Token::Le, 2),
        ('<', _) => (Token::Lt, 1),
        ('>', Some('=')) => (Token::Ge, 2),
        ('>', _) => (Token::Gt, 1),

        _ => return None,
    };
    cursor.advance_by(n);
    Some(token)
}
