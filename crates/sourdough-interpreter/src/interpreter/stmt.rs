use crate::interpreter::Interpreter;
use crate::signal::{Result, Signal};
use sourdough_runtime::{Error, Function, Value};
use sourdough_syntax::ast::{Assign, Expr, ExprStmt, FnDef, If, Let, Return, Stmt, While};

impl Interpreter {
    pub(super) fn eval_stmt(&mut self, stmt: &Stmt) -> Result<()> {
        match stmt {
            Stmt::ExprStmt(node) => self.eval_expr_stmt(node),
            Stmt::FnDef(node) => self.eval_fn_def(node),
            Stmt::Let(node) => self.eval_let(node),
            Stmt::Assign(node) => self.eval_assign(node),
            Stmt::If(node) => self.eval_if(node),
            Stmt::While(node) => self.eval_while(node),
            Stmt::Return(node) => self.eval_return(node),
        }
    }

    fn eval_expr_stmt(&mut self, node: &ExprStmt) -> Result<()> {
        let _ = self.eval_expr(node.expr())?;
        Ok(())
    }

    fn eval_fn_def(&mut self, node: &FnDef) -> Result<()> {
        let params = node.params().clone();
        let body = node.body().clone();
        let env = self.env.clone();

        let value = Value::function(Function::new(params, body, env));
        self.env.define(node.ident(), value)?;

        Ok(())
    }

    fn eval_let(&mut self, node: &Let) -> Result<()> {
        let value = self.eval_expr(node.init())?;
        self.env.define(node.ident(), value)?;
        Ok(())
    }

    fn eval_assign(&mut self, node: &Assign) -> Result<()> {
        let value = self.eval_expr(node.value())?;
        match node.target() {
            Expr::Ident(ident) => self.env.set(ident.name(), value)?,
            _ => Err(Error::InvalidAssignmentTarget)?,
        }
        Ok(())
    }

    fn eval_if(&mut self, node: &If) -> Result<()> {
        self.with_scope(|this| {
            if this.eval_expr(node.cond())?.try_as_boolean()? {
                this.eval_block(node.then_body())
            } else if let Some(else_body) = node.else_body() {
                this.eval_block(else_body)
            } else {
                Ok(())
            }
        })
    }

    fn eval_while(&mut self, node: &While) -> Result<()> {
        while self.eval_expr(node.cond())?.try_as_boolean()? {
            self.with_scope(|this| this.eval_block(node.body()))?;
        }
        Ok(())
    }

    fn eval_return(&mut self, node: &Return) -> Result<()> {
        let value = self.eval_expr(node.value())?;
        Err(Signal::Return(value))
    }
}
