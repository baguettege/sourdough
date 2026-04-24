use sourdough_syntax::ast::Block;
use crate::env::Env;

#[derive(Debug)]
pub struct Function {
    params: Vec<String>,
    body: Block,
    env: Env,
}

impl Function {
    pub fn new(params: Vec<String>, body: Block, env: Env) -> Self {
        Self { params, body, env }
    }

    pub fn params(&self) -> &[String] {
        &self.params
    }

    pub fn body(&self) -> &Block {
        &self.body
    }

    pub fn env(&self) -> &Env {
        &self.env
    }
}
