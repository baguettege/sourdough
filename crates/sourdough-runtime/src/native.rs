use crate::{Env, Native, Value, Result, Error};

pub struct Lib {
    natives: &'static [Native],
}

impl Lib {
    pub const fn new(natives: &'static [Native]) -> Self {
        Self { natives }
    }

    pub const fn natives(&self) -> &'static [Native] {
        self.natives
    }
}

pub struct Ctx<'a> {
    env: &'a mut Env,
}

impl<'a> Ctx<'a> {
    pub fn new(env: &'a mut Env) -> Self {
        Self { env }
    }

    pub fn env(&'a mut self) -> &'a mut Env {
        self.env
    }
}

pub trait Args {
    fn require(&self, index: usize) -> Result<Value>;
}

impl Args for [Value] {
    fn require(&self, index: usize) -> Result<Value> {
        self.get(index)
            .cloned()
            .ok_or_else(|| Error::ArityMismatch {
                expected: index + 1,
                got: self.len(), 
            })
    }
}
