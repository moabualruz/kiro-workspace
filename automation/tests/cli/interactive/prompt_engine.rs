#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::interactive::models::ValidationRules;

    #[test]
    fn test_prompt_engine_creation() {
        let _engine = DefaultPromptEngine::new();
        assert_eq!(
            DefaultPromptEngine::get_input_type_name(&InputType::Text),
            "text"
        );
        assert_eq!(
            DefaultPromptEngine::get_input_type_name(&InputType::Number),
            "number"
        );
    }

    #[test]
    fn test_prompt_renderer_creation() {
        let renderer = PromptRenderer::new();
        assert!(!renderer.compact_mode);
        assert!(renderer.use_colors);
    }

    #[test]
    fn test_prompt_renderer_full_format_required() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "name".to_string(),
            "Enter your name".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("name: Enter your name"));
        assert!(rendered.contains("Format: text"));
        assert!(!rendered.contains("Optional"));
        assert!(rendered.contains("> "));
    }

    #[test]
    fn test_prompt_renderer_full_format_optional_with_default() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "age".to_string(),
            "Enter your age".to_string(),
            "number".to_string(),
            ValidationRules::new(InputType::Number),
        )
        .optional()
        .with_default("25".to_string());

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("age: Enter your age"));
        assert!(rendered.contains("Optional"));
        assert!(rendered.contains("default: 25"));
    }

    #[test]
    fn test_prompt_renderer_full_format_with_help() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "email".to_string(),
            "Enter your email".to_string(),
            "email".to_string(),
            ValidationRules::new(InputType::Email),
        )
        .with_help("Use your work email address".to_string());

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("Help: Use your work email address"));
    }

    #[test]
    fn test_prompt_renderer_compact_format() {
        let renderer = PromptRenderer::with_settings(true, true);
        let prompt = InputPrompt::new(
            "name".to_string(),
            "Enter your name".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("name (text):"));
        assert!(!rendered.contains("Format:"));
    }

    #[test]
    fn test_prompt_renderer_compact_format_optional() {
        let renderer = PromptRenderer::with_settings(true, true);
        let prompt = InputPrompt::new(
            "age".to_string(),
            "Enter your age".to_string(),
            "number".to_string(),
            ValidationRules::new(InputType::Number),
        )
        .optional()
        .with_default("25".to_string());

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("age (number)"));
        assert!(rendered.contains("[optional"));
        assert!(rendered.contains("default: 25"));
    }

    #[test]
    fn test_display_field_info() {
        let renderer = PromptRenderer::new();
        let info = renderer.display_field_info("username", "Your login username");
        assert_eq!(info, "username: Your login username");
    }

    #[test]
    fn test_display_format() {
        let renderer = PromptRenderer::new();
        let format = renderer.display_format("email");
        assert_eq!(format, "Format: email");
    }

    #[test]
    fn test_display_optional_info_with_default() {
        let renderer = PromptRenderer::new();
        let info = renderer.display_optional_info(Some("default_value"));
        assert_eq!(info, "(Optional, default: default_value)");
    }

    #[test]
    fn test_display_optional_info_without_default() {
        let renderer = PromptRenderer::new();
        let info = renderer.display_optional_info(None);
        assert_eq!(info, "(Optional)");
    }

    #[test]
    fn test_display_help() {
        let renderer = PromptRenderer::new();
        let help = renderer.display_help("This is help text");
        assert_eq!(help, "Help: This is help text");
    }

    #[test]
    fn test_input_reader_creation() {
        let reader = InputReader::new();
        assert!(!reader.allow_multiline);
        assert_eq!(reader.max_lines, None);
    }

    #[test]
    fn test_input_reader_multiline_creation() {
        let reader = InputReader::with_multiline(Some(10));
        assert!(reader.allow_multiline);
        assert_eq!(reader.max_lines, Some(10));
    }

    #[test]
    fn test_input_reader_default() {
        let reader = InputReader::default();
        assert!(!reader.allow_multiline);
    }

    #[test]
    fn test_default_prompt_engine_creation() {
        let engine = DefaultPromptEngine::new();
        assert_eq!(
            DefaultPromptEngine::get_input_type_name(&InputType::Text),
            "text"
        );
    }

    #[test]
    fn test_default_prompt_engine_with_multiline() {
        let _engine = DefaultPromptEngine::with_multiline_support(Some(5));
        // Engine created successfully
    }

    #[test]
    fn test_convert_input_type_text() {
        let result = DefaultPromptEngine::convert_input_type("hello", &InputType::Text);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "hello");
    }

    #[test]
    fn test_convert_input_type_number_valid() {
        let result = DefaultPromptEngine::convert_input_type("42", &InputType::Number);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "42");
    }

    #[test]
    fn test_convert_input_type_number_float() {
        let result = DefaultPromptEngine::convert_input_type("3.14", &InputType::Number);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "3.14");
    }

    #[test]
    fn test_convert_input_type_number_invalid() {
        let result = DefaultPromptEngine::convert_input_type("not_a_number", &InputType::Number);
        assert!(result.is_err());
    }

    #[test]
    fn test_convert_input_type_path_valid() {
        let result = DefaultPromptEngine::convert_input_type("/path/to/file", &InputType::Path);
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_input_type_path_empty() {
        let result = DefaultPromptEngine::convert_input_type("", &InputType::Path);
        assert!(result.is_err());
    }

    #[test]
    fn test_convert_input_type_choice_valid() {
        let choices = vec!["option1".to_string(), "option2".to_string()];
        let result =
            DefaultPromptEngine::convert_input_type("option1", &InputType::Choice(choices));
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_input_type_choice_invalid() {
        let choices = vec!["option1".to_string(), "option2".to_string()];
        let result =
            DefaultPromptEngine::convert_input_type("option3", &InputType::Choice(choices));
        assert!(result.is_err());
    }

    #[test]
    fn test_convert_input_type_email_valid() {
        let result = DefaultPromptEngine::convert_input_type("user@example.com", &InputType::Email);
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_input_type_email_invalid() {
        let result = DefaultPromptEngine::convert_input_type("not_an_email", &InputType::Email);
        assert!(result.is_err());
    }

    #[test]
    fn test_convert_input_type_url_valid_https() {
        let result =
            DefaultPromptEngine::convert_input_type("https://example.com", &InputType::Url);
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_input_type_url_valid_http() {
        let result = DefaultPromptEngine::convert_input_type("http://example.com", &InputType::Url);
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_input_type_url_invalid() {
        let result = DefaultPromptEngine::convert_input_type("example.com", &InputType::Url);
        assert!(result.is_err());
    }

    // Property 8: Prompt Format Display
    // **Validates: Requirements F6-2-1.1, F6-2-1.2**
    // For any input prompt, the system displays the field name and expected format before requesting input.

    #[test]
    fn test_prompt_displays_field_name() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "username".to_string(),
            "Enter your username".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("username"));
    }

    #[test]
    fn test_prompt_displays_format() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "age".to_string(),
            "Enter your age".to_string(),
            "number".to_string(),
            ValidationRules::new(InputType::Number),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("Format: number"));
    }

    #[test]
    fn test_prompt_displays_description() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "email".to_string(),
            "Enter your email address".to_string(),
            "email".to_string(),
            ValidationRules::new(InputType::Email),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("Enter your email address"));
    }

    #[test]
    fn test_prompt_displays_optional_indicator() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "phone".to_string(),
            "Enter your phone number".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        )
        .optional();

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("Optional"));
    }

    #[test]
    fn test_prompt_displays_default_value() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "country".to_string(),
            "Enter your country".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        )
        .optional()
        .with_default("USA".to_string());

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("default: USA"));
    }

    #[test]
    fn test_prompt_format_display_consistency() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "name".to_string(),
            "Enter your name".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let rendered1 = renderer.render(&prompt);
        let rendered2 = renderer.render(&prompt);

        // Same prompt should render identically
        assert_eq!(rendered1, rendered2);
    }

    #[test]
    fn test_prompt_compact_format_displays_field_and_format() {
        let renderer = PromptRenderer::with_settings(true, true);
        let prompt = InputPrompt::new(
            "username".to_string(),
            "Enter your username".to_string(),
            "text".to_string(),
            ValidationRules::new(InputType::Text),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("username"));
        assert!(rendered.contains("text"));
    }

    #[test]
    fn test_prompt_with_all_fields() {
        let renderer = PromptRenderer::new();
        let prompt = InputPrompt::new(
            "email".to_string(),
            "Enter your email address".to_string(),
            "email".to_string(),
            ValidationRules::new(InputType::Email),
        )
        .optional()
        .with_default("user@example.com".to_string())
        .with_help("Use your work email".to_string());

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("email"));
        assert!(rendered.contains("Enter your email address"));
        assert!(rendered.contains("Format: email"));
        assert!(rendered.contains("Optional"));
        assert!(rendered.contains("default: user@example.com"));
        assert!(rendered.contains("Help: Use your work email"));
    }

    #[test]
    fn test_input_reader_handles_different_types() {
        let reader = InputReader::new();
        // Just verify the reader can be created for different types
        // Note: We don't actually call read_input_type as it would try to read from stdin
        assert!(!reader.allow_multiline);
    }

    #[test]
    fn test_prompt_renderer_with_choice_type() {
        let renderer = PromptRenderer::new();
        let choices = vec!["option1".to_string(), "option2".to_string()];
        let prompt = InputPrompt::new(
            "choice".to_string(),
            "Select an option".to_string(),
            "choice".to_string(),
            ValidationRules::new(InputType::Choice(choices)),
        );

        let rendered = renderer.render(&prompt);
        assert!(rendered.contains("choice"));
        assert!(rendered.contains("Select an option"));
    }
}

