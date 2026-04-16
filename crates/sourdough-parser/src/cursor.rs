use sourdough_syntax::token::Token;

pub(crate) struct Cursor<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    pub(crate) fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    pub(crate) fn peek_ahead(&self, n: usize) -> Option<&Token> {
        self.tokens.get(self.pos + n)
    }

    pub(crate) fn peek(&self) -> Option<&Token> {
        self.peek_ahead(0)
    }

    pub(crate) fn advance(&mut self) -> Option<&Token> {
        match self.tokens.get(self.pos) {
            None => None,
            Some(token) => {
                self.pos += 1;
                Some(token)
            },
        }
    }

    pub(crate) fn match_next(&mut self, token: Token) -> bool {
        if self.peek() == Some(&token) {
            self.advance();
            true
        } else {
            false
        }
    }
}
