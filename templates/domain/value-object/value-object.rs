use std::fmt;

/// {{ValueObjectName}} value object
/// 
/// Immutable value object representing {{valueObjectName}}.
/// Equality is based on value, not identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct {{ValueObjectName}} {
    {{property1}}: {{property1Type}},
}

impl {{ValueObjectName}} {
    /// Creates a new {{ValueObjectName}}
    pub fn new({{property1}}: {{property1Type}}) -> Result<Self, String> {
        let value_object = Self { {{property1}} };
        value_object.validate()?;
        Ok(value_object)
    }

    /// Validates the value object's invariants
    fn validate(&self) -> Result<(), String> {
        if self.{{property1}}.is_empty() {
            return Err("{{Property1}} cannot be empty".to_string());
        }
        // Add more validation rules here
        Ok(())
    }

    /// Gets the value
    pub fn {{property1}}(&self) -> &{{property1Type}} {
        &self.{{property1}}
    }

    /// Example method that returns a new instance with modified value
    pub fn with_{{property1}}(&self, new_{{property1}}: {{property1Type}}) -> Result<Self, String> {
        Self::new(new_{{property1}})
    }

    /// Factory method for creating {{ValueObjectName}} from string
    pub fn from(value: String) -> Result<Self, String> {
        Self::new(value)
    }
}

impl fmt::Display for {{ValueObjectName}} {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.{{property1}})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_valid_{{value_object_name}}() {
        let {{value_object_name}} = {{ValueObjectName}}::new("valid_value".to_string());
        assert!({{value_object_name}}.is_ok());
    }

    #[test]
    fn test_create_invalid_{{value_object_name}}() {
        let {{value_object_name}} = {{ValueObjectName}}::new("".to_string());
        assert!({{value_object_name}}.is_err());
    }

    #[test]
    fn test_equality() {
        let {{value_object_name}}1 = {{ValueObjectName}}::new("value".to_string()).unwrap();
        let {{value_object_name}}2 = {{ValueObjectName}}::new("value".to_string()).unwrap();
        assert_eq!({{value_object_name}}1, {{value_object_name}}2);
    }
}
