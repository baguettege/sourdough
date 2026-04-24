use crate::interpreter::Interpreter;
use crate::signal::Result;
use sourdough_syntax::ast::Block;

impl Interpreter {
    pub(super) fn with_scope<F, R>(&mut self, f: F) -> Result<R>
    where
        F: FnOnce(&mut Self) -> Result<R>,
    {
        self.env.enter_scope();
        let result = f(self);
        self.env.exit_scope()?;
        result
    }
    
    pub(super) fn eval_block(&mut self, block: &Block) -> Result<()> {
        block.iter().try_for_each(|stmt| self.eval_stmt(stmt))
    }
}
