use sourdough_runtime::{Error, Value};

#[derive(Debug)]
pub(crate) enum Signal {
    Error(Error),
    Return(Value),
}

impl From<Error> for Signal {
    fn from(error: Error) -> Self {
        Self::Error(error)
    }
}

pub(crate) type Result<T> = std::result::Result<T, Signal>;
