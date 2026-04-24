use sourdough_runtime::{Args, Ctx, Lib, Native, Result, Value};

pub const IO: &'static Lib = &Lib::new(&[
    Native::new("println", println),
    Native::new("eprintln", eprintln),
]);

fn println(_ctx: &mut Ctx, args: &[Value]) -> Result<Value> {
    println!("{}", args.require(0)?.try_as_string()?);
    Ok(Value::Nil)
}

fn eprintln(_ctx: &mut Ctx, args: &[Value]) -> Result<Value> {
    eprintln!("{}", args.require(0)?.try_as_string()?);
    Ok(Value::Nil)
}

