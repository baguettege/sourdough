use crate::ast::expr::Expr;

pub type Block = Vec<Stmt>;

ast! {
    Stmt {
        ExprStmt { expr: Expr },
        FnDef { ident: String, params: Vec<String>, body: Block },
        Let { ident: String, init: Expr },
        Assign { target: Expr, value: Expr },
        If { cond: Expr, then_body: Block, else_body: Option<Block> },
        While { cond: Expr, body: Block },
        Return { value: Expr },
    }
}
