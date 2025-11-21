// Template: Trait Implementation
// Use this template when implementing a trait with associated types and methods
// Replace {{TraitName}} with trait name, {{Type}} with concrete type

/// Example trait definition
pub trait {{TraitName}} {
    /// Associated type for the result
    type Output;

    /// Associated type for errors
    type Error;

    /// Process input and return output
    fn process(&self, input: &str) -> Result<Self::Output, Self::Error>;

    /// Optional method with default implementation
    fn validate(&self, input: &str) -> bool {
        !input.is_empty()
    }
}

/// Concrete implementation
pub struct {{Type}};

#[derive(Debug)]
pub enum {{Type}}Error {
    InvalidInput(String),
    ProcessingFailed(String),
}

impl std::fmt::Display for {{Type}}Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            {{Type}}Error::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            {{Type}}Error::ProcessingFailed(msg) => write!(f, "Processing failed: {}", msg),
        }
    }
}

impl std::error::Error for {{Type}}Error {}

impl {{TraitName}} for {{Type}} {
    type Output = String;
    type Error = {{Type}}Error;

    fn process(&self, input: &str) -> Result<Self::Output, Self::Error> {
        // Validate input first
        if !self.validate(input) {
            return Err({{Type}}Error::InvalidInput(
                "Input cannot be empty".to_string(),
            ));
        }

        // Process the input
        let result = input.to_uppercase();

        Ok(result)
    }

    fn validate(&self, input: &str) -> bool {
        !input.is_empty() && input.len() < 1000
    }
}

// Generic implementation for multiple types
pub struct GenericProcessor<T: {{TraitName}}> {
    processor: T,
}

impl<T: {{TraitName}}> GenericProcessor<T> {
    pub fn new(processor: T) -> Self {
        GenericProcessor { processor }
    }

    pub fn execute(&self, input: &str) -> Result<T::Output, T::Error> {
        self.processor.process(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_valid_input() {
        let processor = {{Type}};
        let result = processor.process("hello");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "HELLO");
    }

    #[test]
    fn test_process_empty_input() {
        let processor = {{Type}};
        let result = processor.process("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate() {
        let processor = {{Type}};
        assert!(processor.validate("valid"));
        assert!(!processor.validate(""));
    }

    #[test]
    fn test_generic_processor() {
        let processor = {{Type}};
        let generic = GenericProcessor::new(processor);
        let result = generic.execute("test");
        assert!(result.is_ok());
    }
}
