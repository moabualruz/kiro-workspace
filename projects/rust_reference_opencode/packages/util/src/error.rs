use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "name", content = "data")]
pub enum NamedError {
    #[error("Unknown error: {message}")]
    UnknownError { message: String },
}

impl NamedError {
    pub fn to_object(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_default()
    }
}

pub trait ErrorExt {
    fn as_named_error(&self) -> NamedError;
}

impl ErrorExt for Box<dyn std::error::Error + Send + Sync> {
    fn as_named_error(&self) -> NamedError {
        NamedError::UnknownError {
            message: self.to_string(),
        }
    }
}
