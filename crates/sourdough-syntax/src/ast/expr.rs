use crate::ast::types::{BinOp, LiteralKind, UnOp};

ast! {
    Expr {
        Literal { kind: LiteralKind },
        Ident { name: String },
        Binary { lhs: Box<Expr>, op: BinOp, rhs: Box<Expr> },
        Unary { op: UnOp, expr: Box<Expr> },
        Call { callee: Box<Expr>, args: Vec<Expr> },
    }
}
