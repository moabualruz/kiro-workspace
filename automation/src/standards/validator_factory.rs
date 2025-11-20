use crate::standards::validator_registry::{CodeValidator, ValidatorRegistry};
use crate::standards::validation_config_manager::StandardRule;
use crate::standards::validation_models::Violation;
use crate::standards::enforcement_types::{ViolationSeverity, CodeLocation};
use anyhow::{anyhow, Result};
use std::sync::Arc;

/// Factory for creating and managing language-specific validators
pub struct ValidatorFactory {
    registry: Arc<ValidatorRegistry>,
}

impl ValidatorFactory {
    /// Create a new validator factory
    pub fn new() -> Self {
        Self {
            registry: Arc::new(ValidatorRegistry::new()),
        }
    }

    /// Create a validator factory with a pre-configured registry
    pub fn with_registry(registry: Arc<ValidatorRegistry>) -> Self {
        Self { registry }
    }

    /// Create a validator factory with all default validators registered
    pub fn with_defaults() -> Result<Self> {
        let factory = Self::new();
        factory.register_default_validators()?;
        Ok(factory)
    }

    /// Register all default validators for common languages
    pub fn register_default_validators(&self) -> Result<()> {
        // Register validators for TypeScript/JavaScript
        self.register_validator("typescript", Arc::new(SyntaxValidator::new("typescript".to_string())))?;
        self.register_validator("typescript", Arc::new(StyleValidator::new("typescript".to_string())))?;
        self.register_validator("typescript", Arc::new(ComplexityValidator::new("typescript".to_string())))?;
        self.register_validator("typescript", Arc::new(SecurityValidator::new("typescript".to_string())))?;

        self.register_validator("javascript", Arc::new(SyntaxValidator::new("javascript".to_string())))?;
        self.register_validator("javascript", Arc::new(StyleValidator::new("javascript".to_string())))?;
        self.register_validator("javascript", Arc::new(ComplexityValidator::new("javascript".to_string())))?;
        self.register_validator("javascript", Arc::new(SecurityValidator::new("javascript".to_string())))?;

        // Register validators for Python
        self.register_validator("python", Arc::new(SyntaxValidator::new("python".to_string())))?;
        self.register_validator("python", Arc::new(StyleValidator::new("python".to_string())))?;
        self.register_validator("python", Arc::new(ComplexityValidator::new("python".to_string())))?;
        self.register_validator("python", Arc::new(SecurityValidator::new("python".to_string())))?;

        // Register validators for Rust
        self.register_validator("rust", Arc::new(SyntaxValidator::new("rust".to_string())))?;
        self.register_validator("rust", Arc::new(StyleValidator::new("rust".to_string())))?;
        self.register_validator("rust", Arc::new(ComplexityValidator::new("rust".to_string())))?;
        self.register_validator("rust", Arc::new(SecurityValidator::new("rust".to_string())))?;

        Ok(())
    }

    /// Register a validator for a language
    pub fn register_validator(
        &self,
        language: &str,
        validator: Arc<dyn CodeValidator>,
    ) -> Result<()> {
        self.registry.register(language, validator)
    }

    /// Get validators for a language
    pub fn get_validators(&self, language: &str) -> Result<Vec<Arc<dyn CodeValidator>>> {
        self.registry.get_validators(language)
    }

    /// Check if validators are available for a language
    pub fn supports_language(&self, language: &str) -> bool {
        self.registry.has_validators(language)
    }

    /// Get all supported languages
    pub fn get_supported_languages(&self) -> Vec<String> {
        self.registry.get_languages()
    }

    /// Validate code against a rule using all available validators
    pub fn validate_rule(
        &self,
        code: &str,
        language: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let validators = self.get_validators(language)?;

        let mut all_violations = Vec::new();

        for validator in validators {
            match validator.validate(code, rule, file_path) {
                Ok(violations) => {
                    all_violations.extend(violations);
                }
                Err(e) => {
                    // Log error but continue with other validators
                    eprintln!(
                        "Validator {} failed for language {}: {}",
                        validator.name(),
                        language,
                        e
                    );
                }
            }
        }

        Ok(all_violations)
    }

    /// Validate code against multiple rules
    pub fn validate_rules(
        &self,
        code: &str,
        language: &str,
        rules: &[StandardRule],
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let mut all_violations = Vec::new();

        for rule in rules {
            match self.validate_rule(code, language, rule, file_path) {
                Ok(violations) => {
                    all_violations.extend(violations);
                }
                Err(e) => {
                    eprintln!("Failed to validate rule {}: {}", rule.id, e);
                }
            }
        }

        Ok(all_violations)
    }

    /// Get the registry
    pub fn registry(&self) -> Arc<ValidatorRegistry> {
        self.registry.clone()
    }
}

impl Default for ValidatorFactory {
    fn default() -> Self {
        Self::new()
    }
}

/// Base validator implementation for common validation patterns
pub struct BaseValidator {
    name: String,
    language: String,
}

impl BaseValidator {
    /// Create a new base validator
    pub fn new(name: String, language: String) -> Self {
        Self { name, language }
    }

    /// Validate using a regex pattern
    pub fn validate_with_pattern(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let pattern = Regex::new(&rule.pattern)
            .map_err(|e| anyhow!("Invalid regex pattern in rule {}: {}", rule.id, e))?;

        let mut violations = Vec::new();

        for mat in pattern.find_iter(code) {
            let match_text = mat.as_str();
            let start = mat.start();
            let end = mat.end();

            // Calculate line and column
            let mut line = 1;
            let mut column = 1;
            for (i, ch) in code.chars().enumerate() {
                if i == start {
                    break;
                }
                if ch == '\n' {
                    line += 1;
                    column = 1;
                } else {
                    column += 1;
                }
            }

            // Extract context
            let context_start = if start > 40 { start - 40 } else { 0 };
            let context_end = if end + 40 < code.len() { end + 40 } else { code.len() };
            let context = code[context_start..context_end].to_string();

            let location = crate::standards::enforcement_types::CodeLocation::new(
                file_path.to_string(),
                line,
                column,
                context,
            );

            let severity = match rule.severity.to_string().as_str() {
                "critical" => ViolationSeverity::Critical,
                "error" => ViolationSeverity::Error,
                "warning" => ViolationSeverity::Warning,
                _ => ViolationSeverity::Info,
            };

            let violation = Violation::new(
                rule.id.clone(),
                rule.name.clone(),
                severity,
                location,
                format!("Violation of rule: {}", rule.name),
                match_text.to_string(),
            );

            violations.push(violation);
        }

        Ok(violations)
    }
}

impl CodeValidator for BaseValidator {
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        self.validate_with_pattern(code, rule, file_path)
    }

    fn supports_language(&self, language: &str) -> bool {
        self.language.eq_ignore_ascii_case(language)
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn language(&self) -> &str {
        &self.language
    }
}

/// Syntax validator for detecting syntax violations
pub struct SyntaxValidator {
    base: BaseValidator,
}

impl SyntaxValidator {
    /// Create a new syntax validator for a language
    pub fn new(language: String) -> Self {
        Self {
            base: BaseValidator::new(format!("SyntaxValidator({})", language), language),
        }
    }

    /// Validate syntax for TypeScript/JavaScript
    fn validate_typescript_syntax(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Check for common syntax issues
        match rule.id.as_str() {
            "ts-missing-semicolon" => {
                // Find lines that should end with semicolon but don't
                let pattern = Regex::new(r"^(?!.*[;{}])\s*(?:let|const|var|return|import|export)\s+.*$")?;
                for (line_num, line) in code.lines().enumerate() {
                    if pattern.is_match(line) && !line.trim().ends_with(';') && !line.trim().ends_with('{') {
                        let location = CodeLocation::new(
                            file_path.to_string(),
                            line_num + 1,
                            line.len(),
                            line.to_string(),
                        );
                        let violation = Violation::new(
                            rule.id.clone(),
                            rule.name.clone(),
                            ViolationSeverity::Warning,
                            location,
                            "Missing semicolon at end of statement".to_string(),
                            line.to_string(),
                        );
                        violations.push(violation);
                    }
                }
            }
            "ts-unused-variable" => {
                // Find declared but unused variables
                let declare_pattern = Regex::new(r"(?:let|const|var)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)")?;
                for cap in declare_pattern.captures_iter(code) {
                    if let Some(var_name) = cap.get(1) {
                        let var_str = var_name.as_str();
                        let usage_pattern = Regex::new(&format!(r"\b{}\b", regex::escape(var_str)))?;
                        let usage_count = usage_pattern.find_iter(code).count();
                        
                        // If variable is declared but only appears once (the declaration), it's unused
                        if usage_count <= 1 {
                            let location = CodeLocation::new(
                                file_path.to_string(),
                                code[..var_name.start()].matches('\n').count() + 1,
                                var_name.start() - code[..var_name.start()].rfind('\n').unwrap_or(0),
                                var_name.as_str().to_string(),
                            );
                            let violation = Violation::new(
                                rule.id.clone(),
                                rule.name.clone(),
                                ViolationSeverity::Info,
                                location,
                                format!("Variable '{}' is declared but never used", var_str),
                                var_name.as_str().to_string(),
                            );
                            violations.push(violation);
                        }
                    }
                }
            }
            _ => {
                // Fall back to pattern matching
                violations = self.base.validate(code, rule, file_path)?;
            }
        }

        Ok(violations)
    }

    /// Validate syntax for Python
    fn validate_python_syntax(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        match rule.id.as_str() {
            "py-missing-colon" => {
                // Find lines that should end with colon but don't
                let pattern = Regex::new(r"^\s*(if|elif|else|for|while|def|class|with|try|except|finally)\b")?;
                for (line_num, line) in code.lines().enumerate() {
                    if pattern.is_match(line) && !line.trim().ends_with(':') {
                        let location = CodeLocation::new(
                            file_path.to_string(),
                            line_num + 1,
                            line.len(),
                            line.to_string(),
                        );
                        let violation = Violation::new(
                            rule.id.clone(),
                            rule.name.clone(),
                            ViolationSeverity::Error,
                            location,
                            "Missing colon at end of statement".to_string(),
                            line.to_string(),
                        );
                        violations.push(violation);
                    }
                }
            }
            _ => {
                violations = self.base.validate(code, rule, file_path)?;
            }
        }

        Ok(violations)
    }
}

impl CodeValidator for SyntaxValidator {
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        match self.language().to_lowercase().as_str() {
            "typescript" | "javascript" | "ts" | "js" => {
                self.validate_typescript_syntax(code, rule, file_path)
            }
            "python" | "py" => {
                self.validate_python_syntax(code, rule, file_path)
            }
            _ => {
                // Fall back to pattern matching for other languages
                self.base.validate(code, rule, file_path)
            }
        }
    }

    fn supports_language(&self, language: &str) -> bool {
        self.base.supports_language(language)
    }

    fn name(&self) -> &str {
        self.base.name()
    }

    fn language(&self) -> &str {
        self.base.language()
    }
}

/// Style validator for detecting style violations
pub struct StyleValidator {
    base: BaseValidator,
}

impl StyleValidator {
    /// Create a new style validator for a language
    pub fn new(language: String) -> Self {
        Self {
            base: BaseValidator::new(format!("StyleValidator({})", language), language),
        }
    }

    /// Validate naming conventions
    fn validate_naming_convention(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Extract the expected naming pattern from rule parameters
        let pattern_name = rule.parameters.get("pattern").map(|s| s.as_str()).unwrap_or("camelCase");

        // Pattern to match variable/function declarations
        let declare_pattern = Regex::new(r"(?:let|const|var|function)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)")?;

        for cap in declare_pattern.captures_iter(code) {
            if let Some(name_match) = cap.get(1) {
                let name = name_match.as_str();
                let matches_pattern = match pattern_name {
                    "camelCase" => {
                        let regex = Regex::new(r"^[a-z][a-zA-Z0-9]*$")?;
                        regex.is_match(name)
                    }
                    "PascalCase" => {
                        let regex = Regex::new(r"^[A-Z][a-zA-Z0-9]*$")?;
                        regex.is_match(name)
                    }
                    "snake_case" => {
                        let regex = Regex::new(r"^[a-z_][a-z0-9_]*$")?;
                        regex.is_match(name)
                    }
                    _ => true,
                };

                if !matches_pattern {
                    let location = CodeLocation::new(
                        file_path.to_string(),
                        code[..name_match.start()].matches('\n').count() + 1,
                        name_match.start() - code[..name_match.start()].rfind('\n').unwrap_or(0),
                        name.to_string(),
                    );

                    let violation = Violation::new(
                        rule.id.clone(),
                        rule.name.clone(),
                        ViolationSeverity::Warning,
                        location,
                        format!("Name '{}' does not follow {} convention", name, pattern_name),
                        name.to_string(),
                    );
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Validate formatting rules
    fn validate_formatting(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();

        match rule.id.as_str() {
            "style-line-length" => {
                let max_length: usize = rule.parameters
                    .get("max_length")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(100);

                for (line_num, line) in code.lines().enumerate() {
                    if line.len() > max_length {
                        let location = CodeLocation::new(
                            file_path.to_string(),
                            line_num + 1,
                            max_length,
                            line.to_string(),
                        );
                        let violation = Violation::new(
                            rule.id.clone(),
                            rule.name.clone(),
                            ViolationSeverity::Warning,
                            location,
                            format!("Line length {} exceeds maximum {}", line.len(), max_length),
                            line.to_string(),
                        );
                        violations.push(violation);
                    }
                }
            }
            "style-trailing-whitespace" => {
                for (line_num, line) in code.lines().enumerate() {
                    if line.ends_with(' ') || line.ends_with('\t') {
                        let location = CodeLocation::new(
                            file_path.to_string(),
                            line_num + 1,
                            line.len(),
                            line.to_string(),
                        );
                        let violation = Violation::new(
                            rule.id.clone(),
                            rule.name.clone(),
                            ViolationSeverity::Info,
                            location,
                            "Line has trailing whitespace".to_string(),
                            line.to_string(),
                        );
                        violations.push(violation);
                    }
                }
            }
            "style-indentation" => {
                let indent_size: usize = rule.parameters
                    .get("indent_size")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(2);

                for (line_num, line) in code.lines().enumerate() {
                    if line.is_empty() || line.chars().all(|c| c.is_whitespace()) {
                        continue;
                    }

                    let leading_spaces = line.len() - line.trim_start().len();
                    if leading_spaces > 0 && leading_spaces % indent_size != 0 {
                        let location = CodeLocation::new(
                            file_path.to_string(),
                            line_num + 1,
                            leading_spaces,
                            line.to_string(),
                        );
                        let violation = Violation::new(
                            rule.id.clone(),
                            rule.name.clone(),
                            ViolationSeverity::Warning,
                            location,
                            format!("Indentation {} is not a multiple of {}", leading_spaces, indent_size),
                            line.to_string(),
                        );
                        violations.push(violation);
                    }
                }
            }
            _ => {
                violations = self.base.validate(code, rule, file_path)?;
            }
        }

        Ok(violations)
    }
}

impl CodeValidator for StyleValidator {
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        if rule.id.contains("naming") {
            self.validate_naming_convention(code, rule, file_path)
        } else if rule.id.contains("style") {
            self.validate_formatting(code, rule, file_path)
        } else {
            self.base.validate(code, rule, file_path)
        }
    }

    fn supports_language(&self, language: &str) -> bool {
        self.base.supports_language(language)
    }

    fn name(&self) -> &str {
        self.base.name()
    }

    fn language(&self) -> &str {
        self.base.language()
    }
}

/// Complexity validator for detecting complexity violations
pub struct ComplexityValidator {
    base: BaseValidator,
}

impl ComplexityValidator {
    /// Create a new complexity validator for a language
    pub fn new(language: String) -> Self {
        Self {
            base: BaseValidator::new(format!("ComplexityValidator({})", language), language),
        }
    }

    /// Calculate cyclomatic complexity of a code block
    fn calculate_complexity(code: &str) -> usize {
        let mut complexity = 1;

        // Count decision points
        let decision_keywords = vec!["if", "else if", "case", "catch", "for", "while"];
        for keyword in decision_keywords {
            complexity += code.matches(keyword).count();
        }

        // Count logical operators
        complexity += code.matches("&&").count();
        complexity += code.matches("||").count();
        complexity += code.matches("?").count(); // Ternary operator

        complexity
    }

    /// Extract functions from code
    fn extract_functions(code: &str) -> Result<Vec<(String, usize, String)>> {
        use regex::Regex;

        let mut functions = Vec::new();
        // Simplified pattern that captures function name and approximate body
        let pattern = Regex::new(r"(?:async\s+)?(?:function|fn)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)\s*\(")?;

        for cap in pattern.captures_iter(code) {
            if let Some(name_match) = cap.get(1) {
                let name = name_match.as_str().to_string();
                let line = code[..name_match.start()].matches('\n').count() + 1;
                // For simplicity, use the entire remaining code as body
                let body = code[name_match.end()..].to_string();
                functions.push((name, line, body));
            }
        }

        Ok(functions)
    }

    /// Validate cyclomatic complexity
    fn validate_cyclomatic_complexity(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let max_complexity: usize = rule.parameters
            .get("max_complexity")
            .and_then(|s| s.parse().ok())
            .unwrap_or(10);

        let mut violations = Vec::new();

        let functions = ComplexityValidator::extract_functions(code)?;
        for (func_name, line_num, body) in functions {
            let complexity = Self::calculate_complexity(&body);
            if complexity > max_complexity {
                let location = CodeLocation::new(
                    file_path.to_string(),
                    line_num,
                    0,
                    format!("function {}", func_name),
                );
                let violation = Violation::new(
                    rule.id.clone(),
                    rule.name.clone(),
                    ViolationSeverity::Warning,
                    location,
                    format!("Function '{}' has cyclomatic complexity {} (max: {})", func_name, complexity, max_complexity),
                    format!("function {} {{ ... }}", func_name),
                );
                violations.push(violation);
            }
        }

        Ok(violations)
    }

    /// Validate function length
    fn validate_function_length(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let max_lines: usize = rule.parameters
            .get("max_lines")
            .and_then(|s| s.parse().ok())
            .unwrap_or(50);

        let mut violations = Vec::new();

        let functions = ComplexityValidator::extract_functions(code)?;
        for (func_name, line_num, body) in functions {
            let line_count = body.matches('\n').count() + 1;
            if line_count > max_lines {
                let location = CodeLocation::new(
                    file_path.to_string(),
                    line_num,
                    0,
                    format!("function {}", func_name),
                );
                let violation = Violation::new(
                    rule.id.clone(),
                    rule.name.clone(),
                    ViolationSeverity::Warning,
                    location,
                    format!("Function '{}' has {} lines (max: {})", func_name, line_count, max_lines),
                    format!("function {} {{ ... }}", func_name),
                );
                violations.push(violation);
            }
        }

        Ok(violations)
    }

    /// Validate nesting depth
    fn validate_nesting_depth(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        let max_depth: usize = rule.parameters
            .get("max_depth")
            .and_then(|s| s.parse().ok())
            .unwrap_or(3);

        let mut violations = Vec::new();

        for (line_num, line) in code.lines().enumerate() {
            let depth = line.chars().take_while(|c| *c == ' ' || *c == '\t').count() / 2;
            if depth > max_depth {
                let location = CodeLocation::new(
                    file_path.to_string(),
                    line_num + 1,
                    depth,
                    line.to_string(),
                );
                let violation = Violation::new(
                    rule.id.clone(),
                    rule.name.clone(),
                    ViolationSeverity::Warning,
                    location,
                    format!("Nesting depth {} exceeds maximum {}", depth, max_depth),
                    line.to_string(),
                );
                violations.push(violation);
            }
        }

        Ok(violations)
    }
}

impl CodeValidator for ComplexityValidator {
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        match rule.id.as_str() {
            "complexity-cyclomatic" => self.validate_cyclomatic_complexity(code, rule, file_path),
            "complexity-function-length" => self.validate_function_length(code, rule, file_path),
            "complexity-nesting-depth" => self.validate_nesting_depth(code, rule, file_path),
            _ => self.base.validate(code, rule, file_path),
        }
    }

    fn supports_language(&self, language: &str) -> bool {
        self.base.supports_language(language)
    }

    fn name(&self) -> &str {
        self.base.name()
    }

    fn language(&self) -> &str {
        self.base.language()
    }
}

/// Security validator for detecting security violations
pub struct SecurityValidator {
    base: BaseValidator,
}

impl SecurityValidator {
    /// Create a new security validator for a language
    pub fn new(language: String) -> Self {
        Self {
            base: BaseValidator::new(format!("SecurityValidator({})", language), language),
        }
    }

    /// Check for SQL injection vulnerabilities
    fn check_sql_injection(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Pattern to detect string concatenation in SQL queries
        let patterns = vec![
            r#"(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE)\s+.*\$\{.*\}"#,
            r#"(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE)\s+.*\+\s*"#,
            r#"query\s*=\s*`.*\$\{.*\}`"#,
        ];

        for pattern_str in patterns {
            if let Ok(pattern) = Regex::new(pattern_str) {
                for mat in pattern.find_iter(code) {
                    let location = CodeLocation::new(
                        file_path.to_string(),
                        code[..mat.start()].matches('\n').count() + 1,
                        mat.start() - code[..mat.start()].rfind('\n').unwrap_or(0),
                        mat.as_str().to_string(),
                    );
                    let violation = Violation::new(
                        rule.id.clone(),
                        rule.name.clone(),
                        ViolationSeverity::Critical,
                        location,
                        "Potential SQL injection vulnerability detected".to_string(),
                        mat.as_str().to_string(),
                    );
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Check for hardcoded secrets
    fn check_hardcoded_secrets(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Patterns for common secrets
        let patterns = vec![
            (r#"(?:password|passwd|pwd)\s*[:=]\s*['"]([^'"]+)['"]"#, "password"),
            (r#"(?:api_key|apikey|api-key)\s*[:=]\s*['"]([^'"]+)['"]"#, "API key"),
            (r#"(?:secret|token)\s*[:=]\s*['"]([^'"]+)['"]"#, "secret/token"),
            (r#"(?:private_key|privatekey)\s*[:=]\s*['"]([^'"]+)['"]"#, "private key"),
        ];

        for (pattern_str, secret_type) in patterns {
            if let Ok(pattern) = Regex::new(pattern_str) {
                for mat in pattern.find_iter(code) {
                    let location = CodeLocation::new(
                        file_path.to_string(),
                        code[..mat.start()].matches('\n').count() + 1,
                        mat.start() - code[..mat.start()].rfind('\n').unwrap_or(0),
                        mat.as_str().to_string(),
                    );
                    let violation = Violation::new(
                        rule.id.clone(),
                        rule.name.clone(),
                        ViolationSeverity::Critical,
                        location,
                        format!("Hardcoded {} detected", secret_type),
                        mat.as_str().to_string(),
                    );
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Check for XSS vulnerabilities
    fn check_xss_vulnerabilities(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Pattern to detect innerHTML usage with user input
        let patterns = vec![
            r"\.innerHTML\s*=\s*(?:user|input|data|param)",
            r"\.innerHTML\s*=\s*`.*\$\{.*\}`",
            r"document\.write\s*\(",
        ];

        for pattern_str in patterns {
            if let Ok(pattern) = Regex::new(pattern_str) {
                for mat in pattern.find_iter(code) {
                    let location = CodeLocation::new(
                        file_path.to_string(),
                        code[..mat.start()].matches('\n').count() + 1,
                        mat.start() - code[..mat.start()].rfind('\n').unwrap_or(0),
                        mat.as_str().to_string(),
                    );
                    let violation = Violation::new(
                        rule.id.clone(),
                        rule.name.clone(),
                        ViolationSeverity::Critical,
                        location,
                        "Potential XSS vulnerability detected".to_string(),
                        mat.as_str().to_string(),
                    );
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Check for insecure deserialization
    fn check_insecure_deserialization(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        use regex::Regex;

        let mut violations = Vec::new();

        // Pattern to detect unsafe deserialization
        let patterns = vec![
            r"JSON\.parse\s*\(\s*(?:user|input|data|param)",
            r"pickle\.loads\s*\(",
            r"eval\s*\(",
            r"Function\s*\(",
        ];

        for pattern_str in patterns {
            if let Ok(pattern) = Regex::new(pattern_str) {
                for mat in pattern.find_iter(code) {
                    let location = CodeLocation::new(
                        file_path.to_string(),
                        code[..mat.start()].matches('\n').count() + 1,
                        mat.start() - code[..mat.start()].rfind('\n').unwrap_or(0),
                        mat.as_str().to_string(),
                    );
                    let violation = Violation::new(
                        rule.id.clone(),
                        rule.name.clone(),
                        ViolationSeverity::Critical,
                        location,
                        "Potential insecure deserialization vulnerability".to_string(),
                        mat.as_str().to_string(),
                    );
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }
}

impl CodeValidator for SecurityValidator {
    fn validate(
        &self,
        code: &str,
        rule: &StandardRule,
        file_path: &str,
    ) -> Result<Vec<Violation>> {
        match rule.id.as_str() {
            "security-sql-injection" => self.check_sql_injection(code, rule, file_path),
            "security-hardcoded-secrets" => self.check_hardcoded_secrets(code, rule, file_path),
            "security-xss" => self.check_xss_vulnerabilities(code, rule, file_path),
            "security-insecure-deserialization" => self.check_insecure_deserialization(code, rule, file_path),
            _ => self.base.validate(code, rule, file_path),
        }
    }

    fn supports_language(&self, language: &str) -> bool {
        self.base.supports_language(language)
    }

    fn name(&self) -> &str {
        self.base.name()
    }

    fn language(&self) -> &str {
        self.base.language()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::validation_config_manager::SeverityLevel;
    use std::collections::HashMap;

    fn create_test_rule() -> StandardRule {
        StandardRule {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: r"let\s+([A-Z][a-zA-Z0-9]*)\s*=".to_string(),
            severity: SeverityLevel::Warning,
            enabled: true,
            parameters: HashMap::new(),
        }
    }

    #[test]
    fn test_validator_factory_creation() {
        let factory = ValidatorFactory::new();
        assert_eq!(factory.get_supported_languages().len(), 0);
    }

    #[test]
    fn test_validator_factory_register() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        assert!(factory.register_validator("typescript", validator).is_ok());
        assert!(factory.supports_language("typescript"));
    }

    #[test]
    fn test_validator_factory_get_validators() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let validators = factory.get_validators("typescript");
        assert!(validators.is_ok());
        assert_eq!(validators.unwrap().len(), 1);
    }

    #[test]
    fn test_base_validator_validate_with_pattern() {
        let validator = BaseValidator::new("test".to_string(), "typescript".to_string());
        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let violations = validator.validate(code, &rule, "test.ts").unwrap();
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_base_validator_supports_language() {
        let validator = BaseValidator::new("test".to_string(), "typescript".to_string());
        assert!(validator.supports_language("typescript"));
        assert!(validator.supports_language("TypeScript"));
        assert!(!validator.supports_language("python"));
    }

    #[test]
    fn test_syntax_validator_creation() {
        let validator = SyntaxValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_style_validator_creation() {
        let validator = StyleValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_complexity_validator_creation() {
        let validator = ComplexityValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_security_validator_creation() {
        let validator = SecurityValidator::new("typescript".to_string());
        assert!(validator.supports_language("typescript"));
    }

    #[test]
    fn test_validator_factory_validate_rule() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let violations = factory.validate_rule(code, "typescript", &rule, "test.ts").unwrap();
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_validator_factory_validate_rules() {
        let factory = ValidatorFactory::new();
        let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        factory.register_validator("typescript", validator).unwrap();

        let rule = create_test_rule();
        let code = "let MyVariable = 5;\nlet AnotherVar = 10;";

        let violations = factory.validate_rules(code, "typescript", &[rule], "test.ts").unwrap();
        assert_eq!(violations.len(), 2);
    }

    #[test]
    fn test_validator_factory_unsupported_language() {
        let factory = ValidatorFactory::new();
        let rule = create_test_rule();
        let code = "let MyVariable = 5;";

        let result = factory.validate_rule(code, "python", &rule, "test.py");
        assert!(result.is_err());
    }
}
