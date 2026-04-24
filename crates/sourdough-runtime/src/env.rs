use crate::{Result, Error};
use crate::value::Value;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Env {
    scopes: Vec<HashMap<String, Value>>,
}

impl Env {
    pub fn new() -> Self {
        Self { scopes: Vec::new() }
    }

    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn exit_scope(&mut self) -> Result<()> {
        self.scopes.pop()
            .map(|_| ())
            .ok_or(Error::ScopeUnderflow)
    }

    pub fn define(&mut self, ident: impl Into<String>, value: Value) -> Result<()> {
        self.scopes.last_mut()
            .ok_or(Error::ScopeUnderflow)?
            .insert(ident.into(), value);
        Ok(())
    }

    pub fn get(&self, ident: &str) -> Result<&Value> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(ident))
            .ok_or_else(|| Error::UndefinedVariable(ident.to_string()))
    }

    pub fn set(&mut self, ident: &str, value: Value) -> Result<()> {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(ident))
            .map(|old| *old = value)
            .ok_or_else(|| Error::UndefinedVariable(ident.to_string()))
    }
}
