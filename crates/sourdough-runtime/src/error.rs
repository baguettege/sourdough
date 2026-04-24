use sourdough_syntax::ast::{BinOp, UnOp};
use crate::value::Type;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("scope underflow")]
    ScopeUnderflow,
    #[error("undefined variable: {0}")]
    UndefinedVariable(String),
    #[error("type mismatch: expected {expected}, got {got}")]
    TypeMismatch { expected: Type, got: Type },
    #[error("invalid return")]
    InvalidReturn,
    #[error("invalid assignment target")]
    InvalidAssignmentTarget,
    #[error("not callable")]
    NotCallable(Type),
    #[error("arity mismatch: expected {expected} args, got {got}")]
    ArityMismatch { expected: usize, got: usize },
    #[error("invalid binary operator {op} for type {ty}")]
    InvalidBinOp { ty: Type, op: BinOp },
    #[error("invalid unary operator {op} for type {ty}")]
    InvalidUnOp { ty: Type, op: UnOp },
    #[error("native function {0} was loaded twice")]
    DuplicateNative(&'static str),
    #[error("cannot cast from {from} to {to}")]
    CannotCast { from: Type, to: Type },
}

pub type Result<T> = std::result::Result<T, Error>;
