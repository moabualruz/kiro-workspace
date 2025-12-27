use serde::{Deserialize, Serialize};
use validator::Validate;

pub struct FnWrapper<T, F> {
    schema: fn(&T) -> Result<T, Box<dyn std::error::Error>>,
    callback: F,
}

impl<T, F, R> FnWrapper<T, F>
where
    F: Fn(T) -> R,
    T: Validate + Clone,
{
    pub fn new(schema_validator: fn(&T) -> Result<T, Box<dyn std::error::Error>>, callback: F) -> Self {
        Self {
            schema: schema_validator,
            callback,
        }
    }

    pub fn call(&self, input: T) -> Result<R, Box<dyn std::error::Error>> {
        let parsed = (self.schema)(&input)?;
        Ok((self.callback)(parsed))
    }

    pub fn force(&self, input: T) -> R {
        (self.callback)(input)
    }

    pub fn schema(&self) -> fn(&T) -> Result<T, Box<dyn std::error::Error>> {
        self.schema
    }
}

pub fn create_fn<T, F, R>(
    schema_validator: fn(&T) -> Result<T, Box<dyn std::error::Error>>,
    callback: F,
) -> FnWrapper<T, F>
where
    F: Fn(T) -> R,
    T: Validate + Clone,
{
    FnWrapper::new(schema_validator, callback)
}
