mod function;
mod native;

pub use function::Function;
pub use native::Native;

use crate::Result;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Type {
    Nil,
    Number,
    Boolean,
    String,
    Function,
    Native,
}

#[derive(Clone, Debug)]
pub enum Value {
    Nil,
    Number(f64),
    Boolean(bool),
    String(Rc<String>),
    Function(Rc<Function>),
    Native(&'static Native),
}

macro_rules! coerce {
    ($self:expr, $pat:pat => $expr:expr, $ty:expr) => {
        match $self {
            $pat => Ok($expr),
            _ => Err($crate::Error::TypeMismatch {
                expected: $ty,
                got: $self.ty(),
            }),
        }
    };
}

impl Value {
    pub fn string(s: impl Into<String>) -> Self {
        Self::String(Rc::new(s.into()))
    }

    pub fn function(f: Function) -> Self {
        Self::Function(Rc::new(f))
    }

    pub fn ty(&self) -> Type {
        match self {
            Value::Nil => Type::Nil,
            Value::Number(_) => Type::Number,
            Value::Boolean(_) => Type::Boolean,
            Value::String(_) => Type::String,
            Value::Function(_) => Type::Function,
            Value::Native(_) => Type::Native,
        }
    }

    pub fn try_as_number(&self) -> Result<f64> {
        coerce!(self, Self::Number(v) => *v, Type::Number)
    }

    pub fn try_as_boolean(&self) -> Result<bool> {
        coerce!(self, Self::Boolean(v) => *v, Type::Boolean)
    }

    pub fn try_as_string(&self) -> Result<Rc<String>> {
        coerce!(self, Self::String(v) => v.clone(), Type::String)
    }

    pub fn try_as_function(&self) -> Result<Rc<Function>> {
        coerce!(self, Self::Function(v) => v.clone(), Type::Function)
    }

    pub fn try_as_native(&self) -> Result<&'static Native> {
        coerce!(self, Self::Native(v) => v, Type::Native)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Nil => write!(f, "nil"),
            Type::Number => write!(f, "number"),
            Type::Boolean => write!(f, "boolean"),
            Type::String => write!(f, "string"),
            Type::Function => write!(f, "function"),
            Type::Native => write!(f, "native"),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Nil => write!(f, "nil"),
            Value::Number(v) => write!(f, "{v}"),
            Value::Boolean(v) => write!(f, "{v}"),
            Value::String(v) => write!(f, "\"{v}\""),
            Value::Function(_) => write!(f, "<function>"),
            Value::Native(v) => write!(f, "<native {}>", v.ident()),
        }
    }
}
