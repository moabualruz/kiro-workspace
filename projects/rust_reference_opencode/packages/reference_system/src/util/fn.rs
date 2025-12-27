use serde::{Deserialize, Serialize};

pub struct FnWrapper<T, R, F>
where
    T: serde::de::DeserializeOwned,
    R: Send + Sync,
    F: Fn(T) -> R + Send + Sync,
{
    schema_validator: Box<dyn Fn(&serde_json::Value) -> Result<T, serde_json::Error> + Send + Sync>,
    callback: F,
}

impl<T, R, F> FnWrapper<T, R, F>
where
    T: serde::de::DeserializeOwned,
    R: Send + Sync,
    F: Fn(T) -> R + Send + Sync,
{
    pub fn new(validator: Box<dyn Fn(&serde_json::Value) -> Result<T, serde_json::Error> + Send + Sync>, callback: F) -> Self {
        FnWrapper {
            schema_validator: validator,
            callback,
        }
    }

    pub fn call(&self, input: &serde_json::Value) -> Result<R, Box<dyn std::error::Error + Send + Sync>> {
        let parsed = (self.schema_validator)(input)?;
        Ok((self.callback)(parsed))
    }

    pub fn force(&self, input: T) -> R {
        (self.callback)(input)
    }
}

pub fn fn_wrapper<T, R, F>(
    schema_validator: Box<dyn Fn(&serde_json::Value) -> Result<T, serde_json::Error> + Send + Sync>,
    callback: F,
) -> FnWrapper<T, R, F>
where
    T: serde::de::DeserializeOwned,
    R: Send + Sync,
    F: Fn(T) -> R + Send + Sync,
{
    FnWrapper::new(schema_validator, callback)
}
