pub enum LiteralKind {
    Nil,
    Number(f64),
    Boolean(bool),
    String(String),
}

#[derive(Copy, Clone)]
pub enum BinOp {
    Mul,
    Div,
    Mod,

    Add,
    Sub,

    Lt,
    Le,
    Gt,
    Ge,

    Eq,
    Ne,

    And,

    Or,
}

#[derive(Copy, Clone)]
pub enum UnOp {
    Not,
    Neg,
}
