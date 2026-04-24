use crate::{Value, Result};
use crate::native::Ctx;

pub type NativeFn = fn(&mut Ctx, &[Value]) -> Result<Value>;

#[derive(Debug, Copy, Clone)]
pub struct Native {
    ident: &'static str,
    function: NativeFn,
}

impl Native {
    pub const fn new(ident: &'static str, function: NativeFn) -> Self {
        Self { ident, function }
    }

    pub const fn ident(&self) -> &'static str {
        self.ident
    }

    pub const fn function(&self) -> NativeFn {
        self.function
    }
}
