use sourdough_runtime::{Args, Ctx, Error, Lib, Native, Result, Type, Value};

pub const CAST: &'static Lib = &Lib::new(&[
    Native::new("string", string),
]);

fn string(_ctx: &mut Ctx, args: &[Value]) -> Result<Value> {
    match args.require(0)? {
        Value::Nil => Ok(Value::string("nil")),
        Value::Number(v) => Ok(Value::string(format!("{v}"))),
        Value::Boolean(v) => Ok(Value::string(format!("{v}"))),
        Value::String(v) => Ok(Value::string(format!("{v}"))),
        Value::Function(_) => Err(Error::CannotCast { from: Type::Function, to: Type::String }),
        Value::Native(_) => Err(Error::CannotCast { from: Type::Native, to: Type::String }),
    }
}

