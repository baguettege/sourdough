use crate::interpreter::Interpreter;
use crate::signal::{Result, Signal};
use sourdough_runtime::{Ctx, Error, Function, Native, Value};
use sourdough_syntax::ast::{BinOp, Binary, Call, Expr, Ident, Literal, LiteralKind, UnOp, Unary};

impl Interpreter {
    pub(super) fn eval_expr(&mut self, expr: &Expr) -> Result<Value> {
        match expr {
            Expr::Literal(node) => self.eval_literal(node),
            Expr::Ident(node) => self.eval_ident(node),
            Expr::Binary(node) => self.eval_binary(node),
            Expr::Unary(node) => self.eval_unary(node),
            Expr::Call(node) => self.eval_call(node),
        }
    }

    fn eval_literal(&mut self, node: &Literal) -> Result<Value> {
        match node.kind() {
            LiteralKind::Nil => Ok(Value::Nil),
            LiteralKind::Number(v) => Ok(Value::Number(*v)),
            LiteralKind::Boolean(v) => Ok(Value::Boolean(*v)),
            LiteralKind::String(v) => Ok(Value::string(v)),
        }
    }

    fn eval_ident(&mut self, node: &Ident) -> Result<Value> {
        let value = self.env.get(node.name())?;
        Ok(value.clone())
    }

    fn eval_binary(&mut self, node: &Binary) -> Result<Value> {
        let lhs = self.eval_expr(node.lhs())?;
        let rhs = self.eval_expr(node.rhs())?;

        let result = match (lhs, node.op(), rhs) {
            (Value::Number(l), BinOp::Mul, Value::Number(r)) => Value::Number(l * r),
            (Value::Number(l), BinOp::Div, Value::Number(r)) => Value::Number(l / r),
            (Value::Number(l), BinOp::Mod, Value::Number(r)) => Value::Number(l % r),
            (Value::Number(l), BinOp::Add, Value::Number(r)) => Value::Number(l + r),
            (Value::Number(l), BinOp::Sub, Value::Number(r)) => Value::Number(l - r),
            (Value::Number(l), BinOp::Lt, Value::Number(r)) => Value::Boolean(l < r),
            (Value::Number(l), BinOp::Le, Value::Number(r)) => Value::Boolean(l <= r),
            (Value::Number(l), BinOp::Gt, Value::Number(r)) => Value::Boolean(l > r),
            (Value::Number(l), BinOp::Ge, Value::Number(r)) => Value::Boolean(l >= r),
            (Value::Number(l), BinOp::Eq, Value::Number(r)) => Value::Boolean(l == r),
            (Value::Number(l), BinOp::Ne, Value::Number(r)) => Value::Boolean(l != r),

            (Value::Boolean(l), BinOp::Eq, Value::Boolean(r)) => Value::Boolean(l == r),
            (Value::Boolean(l), BinOp::Ne, Value::Boolean(r)) => Value::Boolean(l != r),
            (Value::Boolean(l), BinOp::And, Value::Boolean(r)) => Value::Boolean(l && r),
            (Value::Boolean(l), BinOp::Or, Value::Boolean(r)) => Value::Boolean(l || r),

            (Value::String(l), BinOp::Add, Value::String(r)) => Value::string(format!("{l}{r}")),
            (Value::String(l), BinOp::Eq, Value::String(r)) => Value::Boolean(l == r),
            (Value::String(l), BinOp::Ne, Value::String(r)) => Value::Boolean(l != r),

            (lhs, op, _) => Err(Error::InvalidBinOp { ty: lhs.ty(), op: *op })?,
        };
        Ok(result)
    }

    fn eval_unary(&mut self, node: &Unary) -> Result<Value> {
        let value = self.eval_expr(node.expr())?;

        let result = match (value, node.op()) {
            (Value::Boolean(v), UnOp::Not) => Value::Boolean(!v),
            (Value::Number(v), UnOp::Neg) => Value::Number(-v),

            (value, op) => Err(Error::InvalidUnOp { ty: value.ty(), op: *op })?
        };
        Ok(result)
    }
}

impl Interpreter {
    fn eval_call(&mut self, node: &Call) -> Result<Value> {
        let callee = match &**node.callee() {
            Expr::Ident(ident) => self.env.get(ident.name())?.clone(),
            Expr::Call(node) => self.eval_call(node)?,
            _ => Err(Error::InvalidAssignmentTarget)?,
        };

        let args = node.args()
            .iter()
            .map(|arg| self.eval_expr(arg))
            .collect::<Result<Vec<_>>>()?;

        match callee {
            Value::Function(f) => self.call_function(&f, &args),
            Value::Native(n) => self.call_native(&n, &args),
            _ => Err(Error::NotCallable(callee.ty()))?,
        }
    }

    fn call_function(&mut self, function: &Function, args: &[Value]) -> Result<Value> {
        self.with_scope(|this| {
            for (arg, param) in args.iter().zip(function.params()) {
                this.env.define(param, arg.clone())?;
            }

            match this.eval_block(function.body()) {
                Ok(()) => Ok(Value::Nil),
                Err(Signal::Return(value)) => Ok(value),
                Err(signal) => Err(signal),
            }
        })
    }

    fn call_native(&mut self, native: &'static Native, args: &[Value]) -> Result<Value> {
        let mut ctx = Ctx::new(&mut self.env);
        Ok(native.function()(&mut ctx, args)?)
    }
}
