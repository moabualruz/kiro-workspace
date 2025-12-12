use crate::{Error, Result};

/// Main processor for the library
#[derive(Debug, Clone)]
pub struct Processor {
    config: ProcessorConfig,
}

#[derive(Debug, Clone)]
struct ProcessorConfig {
    uppercase: bool,
}

impl Processor {
    /// Create a new processor with default configuration
    pub fn new() -> Self {
        Processor {
            config: ProcessorConfig { uppercase: true },
        }
    }

    /// Create a processor with custom configuration
    pub fn with_config(uppercase: bool) -> Self {
        Processor {
            config: ProcessorConfig { uppercase },
        }
    }

    /// Process input string
    pub fn process(&self, input: &str) -> Result<String> {
        if input.is_empty() {
            return Err(Error::InvalidInput("Input cannot be empty".to_string()));
        }

        let result = if self.config.uppercase {
            input.to_uppercase()
        } else {
            input.to_lowercase()
        };

        Ok(result)
    }

    /// Process multiple inputs
    pub fn process_batch(&self, inputs: &[&str]) -> Result<Vec<String>> {
        inputs.iter().map(|input| self.process(input)).collect()
    }
}

impl Default for Processor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_uppercase() {
        let processor = Processor::new();
        let result = processor.process("hello").unwrap();
        assert_eq!(result, "HELLO");
    }

    #[test]
    fn test_process_lowercase() {
        let processor = Processor::with_config(false);
        let result = processor.process("HELLO").unwrap();
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_process_empty_input() {
        let processor = Processor::new();
        let result = processor.process("");
        assert!(result.is_err());
    }

    #[test]
    fn test_process_batch() {
        let processor = Processor::new();
        let results = processor.process_batch(&["hello", "world"]).unwrap();
        assert_eq!(results, vec!["HELLO", "WORLD"]);
    }
}
