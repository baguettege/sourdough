pub(crate) struct Cursor<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    pub(crate) fn is_at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    pub(crate) fn peek_ahead(&self, n: usize) -> Option<char> {
        self.input[self.pos + n..].chars().next()
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.peek_ahead(0)
    }

    pub(crate) fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    pub(crate) fn advance_while(&mut self, mut f: impl FnMut(char) -> bool) -> &str {
        let start = self.pos;
        while matches!(self.peek(), Some(c) if f(c)) {
            self.advance();
        }
        &self.input[start..self.pos]
    }

    pub(crate) fn advance_by(&mut self, n: usize) -> &str {
        let start = self.pos;
        for _ in 0..n {
            self.advance();
        }
        &self.input[start..self.pos]
    }
}
