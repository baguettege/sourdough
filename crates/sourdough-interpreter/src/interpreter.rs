use sourdough_runtime::{Env, Error, Lib, Value};
use sourdough_syntax::ast::Program;
use crate::signal::Signal;

mod stmt;
mod expr;
mod helpers;

pub struct Interpreter {
    env: Env,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut interp = Self { env: Env::new() };
        interp.env.enter_scope();
        interp
    }

    pub fn run(mut self, program: &Program) -> sourdough_runtime::Result<()> {
        match self.eval_block(program) {
            Ok(()) => Ok(()),
            Err(Signal::Error(e)) => Err(e),
            Err(Signal::Return(_)) => Err(Error::InvalidReturn),
        }
    }
}

impl Interpreter {
    pub fn load(&mut self, lib: &'static Lib) -> sourdough_runtime::Result<()> {
        for native in lib.natives() {
            let ident = native.ident();
            self.env.define(ident, Value::Native(native))
                .map_err(|_| Error::DuplicateNative(ident))?;
        }
        Ok(())
    }
}
