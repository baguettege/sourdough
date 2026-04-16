use std::fmt::{Formatter, Result};

mod types {
    use std::fmt::{Display, Formatter, Result};
    use crate::ast::{BinOp, LiteralKind, UnOp};

    impl Display for LiteralKind {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            match self {
                LiteralKind::Nil => write!(f, "nil"),
                LiteralKind::Number(v) => write!(f, "{v}"),
                LiteralKind::Boolean(v) => write!(f, "{v}"),
                LiteralKind::String(v) => write!(f, "\"{v}\""),
            }
        }
    }

    impl Display for BinOp {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            match self {
                BinOp::Mul => write!(f, "*"),
                BinOp::Div => write!(f, "/"),
                BinOp::Mod => write!(f, "%"),
                BinOp::Add => write!(f, "+"),
                BinOp::Sub => write!(f, "-"),
                BinOp::Lt => write!(f, "<"),
                BinOp::Le => write!(f, "<="),
                BinOp::Gt => write!(f, ">"),
                BinOp::Ge => write!(f, ">="),
                BinOp::Eq => write!(f, "=="),
                BinOp::Ne => write!(f, "!="),
                BinOp::And => write!(f, "and"),
                BinOp::Or => write!(f, "or"),
            }
        }
    }

    impl Display for UnOp {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            match self {
                UnOp::Not => write!(f, "!"),
                UnOp::Neg => write!(f, "-"),
            }
        }
    }
}

mod expr {
    use std::fmt::{Display, Formatter, Result};
    use crate::ast::{Binary, Call, Expr, Ident, Literal, Unary};
    use crate::ast::display::fmt_comma_separated;

    impl Display for Expr {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            match self {
                Expr::Literal(node) => write!(f, "{node}"),
                Expr::Ident(node) => write!(f, "{node}"),
                Expr::Binary(node) => write!(f, "{node}"),
                Expr::Unary(node) => write!(f, "{node}"),
                Expr::Call(node) => write!(f, "{node}"),
            }
        }
    }

    impl Display for Literal {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{}", self.kind())
        }
    }

    impl Display for Ident {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{}", self.name())
        }
    }

    impl Display for Binary {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{} {} {}", self.lhs(), self.op(), self.rhs())
        }
    }

    impl Display for Unary {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{}{}", self.op(), self.expr())
        }
    }

    impl Display for Call {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{}(", self.callee())?;
            fmt_comma_separated(
                self.args(),
                |arg, f| write!(f, "{arg}"),
                f,
            )?;
            write!(f, ")")
        }
    }
}

mod stmt {
    use std::fmt::{Display, Formatter, Result};
    use crate::ast::{Assign, Block, ExprStmt, FnDef, If, Let, Return, Stmt, While};
    use crate::ast::display::fmt_comma_separated;

    fn fmt_block(block: &Block, f: &mut Formatter) -> Result {
        writeln!(f, "{{")?;
        for stmt in block {
            writeln!(f, "{stmt}")?;
        }
        write!(f, "}}")
    }

    impl Display for Stmt {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            match self {
                Stmt::ExprStmt(node) => write!(f, "{node}"),
                Stmt::FnDef(node) => write!(f, "{node}"),
                Stmt::Let(node) => write!(f, "{node}"),
                Stmt::Assign(node) => write!(f, "{node}"),
                Stmt::If(node) => write!(f, "{node}"),
                Stmt::While(node) => write!(f, "{node}"),
                Stmt::Return(node) => write!(f, "{node}"),
            }
        }
    }

    impl Display for ExprStmt {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{};", self.expr())
        }
    }

    impl Display for FnDef {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "fn {}(", self.ident())?;
            fmt_comma_separated(
                self.params(),
                |param, f| write!(f, "{param}"),
                f,
            )?;
            write!(f, ") ")?;

            fmt_block(self.body(), f)
        }
    }

    impl Display for Let {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "let {} = {};", self.ident(), self.init())
        }
    }

    impl Display for Assign {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "{} = {};", self.target(), self.value())
        }
    }

    impl Display for If {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "if {} ", self.cond())?;

            fmt_block(self.then_body(), f)?;
            if let Some(else_body) = self.else_body() {
                fmt_block(else_body, f)?;
            }

            Ok(())
        }
    }

    impl Display for While {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "while {} ", self.cond())?;
            fmt_block(self.body(), f)
        }
    }

    impl Display for Return {
        fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "return {};", self.value())
        }
    }
}

fn fmt_comma_separated<T, F>(items: &[T], mut fmt_item: F, f: &mut Formatter) -> Result
where
    F: FnMut(&T, &mut Formatter) -> Result,
{
    for (i, elem) in items.iter().enumerate() {
        if i > 0 { write!(f, ", ")?; }
        fmt_item(elem, f)?;
    }

    Ok(())
}
