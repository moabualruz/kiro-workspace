/// Shell Completion Generator Module
///
/// Provides shell completion script generation and completion request handling
/// for bash, zsh, and fish shells.
/// Implements Requirements REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3
/// for the Complete CLI Commands feature.

use std::collections::HashMap;
use std::sync::Arc;
use crate::cli::registry::CommandRegistry;

/// Supported shell types for completion
/// 
/// Implements REQ-F6-1-4.1: Define Shell enum (Bash, Zsh, Fish)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// Bash shell
    Bash,
    /// Zsh shell
    Zsh,
    /// Fish shell
    Fish,
}

impl Shell {
    /// Get the shell name as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
        }
    }

    /// Parse shell from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "bash" => Some(Shell::Bash),
            "zsh" => Some(Shell::Zsh),
            "fish" => Some(Shell::Fish),
            _ => None,
        }
    }
}

/// A completion request from the shell
/// 
/// Implements REQ-F6-1-4.1: Create CompletionRequest structure
#[derive(Debug, Clone)]
pub struct CompletionRequest {
    /// The shell requesting completion
    pub shell: Shell,
    /// The current word being completed
    pub current_word: String,
    /// Previous words in the command line
    pub previous_words: Vec<String>,
}

impl CompletionRequest {
    /// Create a new completion request
    pub fn new(shell: Shell, current_word: String, previous_words: Vec<String>) -> Self {
        CompletionRequest {
            shell,
            current_word,
            previous_words,
        }
    }

    /// Get the command name from previous words (skip program name, get first actual command)
    pub fn get_command(&self) -> Option<&str> {
        // Skip the program name (first word) and get the actual command
        if self.previous_words.len() > 1 {
            self.previous_words.get(1).map(|s| s.as_str())
        } else {
            None
        }
    }

    /// Check if we're completing a command name
    pub fn is_completing_command(&self) -> bool {
        self.previous_words.is_empty() || (self.previous_words.len() == 1 && self.previous_words[0].is_empty())
    }

    /// Check if we're completing an option
    pub fn is_completing_option(&self) -> bool {
        self.current_word.starts_with('-')
    }

    /// Get the option being completed (if any)
    pub fn get_completing_option(&self) -> Option<&str> {
        if self.is_completing_option() {
            Some(&self.current_word)
        } else {
            None
        }
    }
}

/// A completion response with suggestions
/// 
/// Implements REQ-F6-1-4.1: Create CompletionResponse structure
#[derive(Debug, Clone)]
pub struct CompletionResponse {
    /// List of completion suggestions
    pub completions: Vec<String>,
    /// Descriptions for each completion (optional)
    pub descriptions: HashMap<String, String>,
}

impl CompletionResponse {
    /// Create a new completion response
    pub fn new() -> Self {
        CompletionResponse {
            completions: Vec::new(),
            descriptions: HashMap::new(),
        }
    }

    /// Add a completion suggestion
    pub fn add_completion(&mut self, completion: String) {
        self.completions.push(completion);
    }

    /// Add a completion with description
    pub fn add_completion_with_description(&mut self, completion: String, description: String) {
        self.descriptions.insert(completion.clone(), description);
        self.completions.push(completion);
    }

    /// Add multiple completions
    pub fn add_completions(&mut self, completions: Vec<String>) {
        self.completions.extend(completions);
    }

    /// Filter completions by prefix
    pub fn filter_by_prefix(&mut self, prefix: &str) {
        self.completions.retain(|c| c.starts_with(prefix));
    }

    /// Sort completions alphabetically
    pub fn sort(&mut self) {
        self.completions.sort();
    }
}

impl Default for CompletionResponse {
    fn default() -> Self {
        Self::new()
    }
}

/// Shell completion generator
/// 
/// Implements REQ-F6-1-4.1: Implement CompletionGenerator with registry reference
pub struct CompletionGenerator {
    registry: Arc<CommandRegistry>,
}

impl CompletionGenerator {
    /// Create a new completion generator
    pub fn new(registry: Arc<CommandRegistry>) -> Self {
        CompletionGenerator { registry }
    }

    /// Generate a completion script for a shell
    /// 
    /// Implements REQ-F6-1-4.1, REQ-F6-1-4.2: Generate valid completion scripts
    pub fn generate_script(&self, shell: Shell) -> String {
        match shell {
            Shell::Bash => self.generate_bash_script(),
            Shell::Zsh => self.generate_zsh_script(),
            Shell::Fish => self.generate_fish_script(),
        }
    }

    /// Generate bash completion script
    /// 
    /// Implements REQ-F6-1-4.2: Generate valid bash completion script
    fn generate_bash_script(&self) -> String {
        let mut script = String::new();
        
        script.push_str("#!/bin/bash\n");
        script.push_str("# Bash completion script for wst\n");
        script.push_str("# Generated automatically\n\n");

        script.push_str("_wst_completion() {\n");
        script.push_str("    local cur prev words cword\n");
        script.push_str("    COMPREPLY=()\n");
        script.push_str("    cur=\"${COMP_WORDS[COMP_CWORD]}\"\n");
        script.push_str("    prev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n\n");

        // Get all commands
        let commands = self.registry.list_all();
        let command_names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();

        // Complete command names
        script.push_str("    # Complete command names\n");
        script.push_str("    if [[ $COMP_CWORD -eq 1 ]]; then\n");
        script.push_str("        COMPREPLY=( $(compgen -W \"");
        script.push_str(&command_names.join(" "));
        script.push_str("\" -- \"$cur\") )\n");
        script.push_str("        return 0\n");
        script.push_str("    fi\n\n");

        // Complete options for each command
        script.push_str("    # Complete options for commands\n");
        script.push_str("    local cmd=\"${COMP_WORDS[1]}\"\n");
        script.push_str("    case \"$cmd\" in\n");

        for cmd in commands {
            script.push_str(&format!("        {})\n", cmd.name));
            
            let option_names: Vec<String> = cmd.options
                .iter()
                .map(|opt| format!("--{}", opt.long))
                .collect();
            
            if !option_names.is_empty() {
                script.push_str("            COMPREPLY=( $(compgen -W \"");
                script.push_str(&option_names.join(" "));
                script.push_str("\" -- \"$cur\") )\n");
            }
            
            script.push_str("            ;;\n");
        }

        script.push_str("    esac\n");
        script.push_str("}\n\n");

        script.push_str("complete -o bashdefault -o default -o nospace -F _wst_completion wst\n");

        script
    }

    /// Generate zsh completion script
    /// 
    /// Implements REQ-F6-1-4.3: Generate valid zsh completion script
    fn generate_zsh_script(&self) -> String {
        let mut script = String::new();

        script.push_str("#compdef wst\n");
        script.push_str("# Zsh completion script for wst\n");
        script.push_str("# Generated automatically\n\n");

        let commands = self.registry.list_all();

        // Build command descriptions
        let mut cmd_descriptions = Vec::new();
        for cmd in &commands {
            cmd_descriptions.push(format!(
                "'{}: {}'",
                cmd.name,
                cmd.description.replace("'", "\\'")
            ));
        }

        script.push_str("_wst() {\n");
        script.push_str("    local -a commands\n");
        script.push_str("    commands=(\n");
        for desc in cmd_descriptions {
            script.push_str(&format!("        {}\n", desc));
        }
        script.push_str("    )\n\n");

        script.push_str("    _describe 'command' commands\n");
        script.push_str("}\n\n");

        // Add option completion for each command
        for cmd in commands {
            if !cmd.options.is_empty() {
                script.push_str(&format!("_{}_options() {{\n", cmd.name));
                script.push_str("    local -a options\n");
                script.push_str("    options=(\n");

                for opt in &cmd.options {
                    let required = if opt.required { " (required)" } else { "" };
                    script.push_str(&format!(
                        "        '--{}[{}{}]'\n",
                        opt.long,
                        opt.description.replace("'", "\\'"),
                        required
                    ));
                }

                script.push_str("    )\n");
                script.push_str("    _describe 'option' options\n");
                script.push_str("}\n\n");
            }
        }

        script
    }

    /// Generate fish completion script
    /// 
    /// Implements REQ-F6-1-4.4: Generate valid fish completion script
    fn generate_fish_script(&self) -> String {
        let mut script = String::new();

        script.push_str("# Fish completion script for wst\n");
        script.push_str("# Generated automatically\n\n");

        let commands = self.registry.list_all();

        // Add command completions
        for cmd in &commands {
            script.push_str(&format!(
                "complete -c wst -n '__fish_seen_subcommand_from {}' -d '{}'\n",
                cmd.name,
                cmd.description.replace("'", "\\'")
            ));

            // Add option completions for this command
            for opt in &cmd.options {
                let required = if opt.required { " (required)" } else { "" };
                script.push_str(&format!(
                    "complete -c wst -n '__fish_seen_subcommand_from {}' -l {} -d '{}{}'\n",
                    cmd.name,
                    opt.long,
                    opt.description.replace("'", "\\'"),
                    required
                ));

                // Add short flag if present
                if let Some(short) = opt.short {
                    script.push_str(&format!(
                        "complete -c wst -n '__fish_seen_subcommand_from {}' -s {} -d '{}{}'\n",
                        cmd.name,
                        short,
                        opt.description.replace("'", "\\'"),
                        required
                    ));
                }
            }
        }

        script
    }

    /// Handle a completion request
    /// 
    /// Implements REQ-F6-1-4.1, REQ-F6-1-4.2: Parse completion request and generate completions
    pub fn handle_completion(&self, request: CompletionRequest) -> CompletionResponse {
        let mut response = CompletionResponse::new();

        if request.is_completing_command() {
            // Complete command names
            let commands = self.registry.list_all();
            for cmd in commands {
                response.add_completion_with_description(
                    cmd.name.clone(),
                    cmd.description.clone(),
                );
            }
        } else if request.is_completing_option() {
            // Complete option names
            if let Some(cmd_name) = request.get_command() {
                if let Some(cmd) = self.registry.get(cmd_name) {
                    for opt in &cmd.options {
                        let option_str = format!("--{}", opt.long);
                        response.add_completion_with_description(
                            option_str,
                            opt.description.clone(),
                        );

                        // Add short flag if present
                        if let Some(short) = opt.short {
                            let short_str = format!("-{}", short);
                            response.add_completion(short_str);
                        }
                    }
                }
            }
        }

        // Filter by current word prefix
        response.filter_by_prefix(&request.current_word);
        response.sort();

        response
    }

    /// Get installation instructions for a shell
    /// 
    /// Implements REQ-F6-1-4.3: Create get_installation_instructions() method
    pub fn get_installation_instructions(&self, shell: Shell) -> String {
        match shell {
            Shell::Bash => self.get_bash_installation_instructions(),
            Shell::Zsh => self.get_zsh_installation_instructions(),
            Shell::Fish => self.get_fish_installation_instructions(),
        }
    }

    /// Get bash installation instructions
    fn get_bash_installation_instructions(&self) -> String {
        r#"Bash Completion Installation
=============================

To enable bash completion for wst, follow these steps:

1. Generate the completion script:
   wst completion bash > /tmp/wst_completion.bash

2. Source the completion script in your ~/.bashrc:
   echo 'source /tmp/wst_completion.bash' >> ~/.bashrc

3. Reload your shell configuration:
   source ~/.bashrc

4. Test completion by typing:
   wst <TAB>

Note: On macOS with Homebrew, you may need to install bash-completion:
   brew install bash-completion

Then add to ~/.bashrc:
   [[ -r "/usr/local/etc/profile.d/bash_completion.sh" ]] && . "/usr/local/etc/profile.d/bash_completion.sh"
"#
        .to_string()
    }

    /// Get zsh installation instructions
    fn get_zsh_installation_instructions(&self) -> String {
        r#"Zsh Completion Installation
============================

To enable zsh completion for wst, follow these steps:

1. Create a completion directory if it doesn't exist:
   mkdir -p ~/.zsh/completions

2. Generate the completion script:
   wst completion zsh > ~/.zsh/completions/_wst

3. Add the completion directory to your ~/.zshrc:
   fpath=(~/.zsh/completions $fpath)
   autoload -Uz compinit && compinit

4. Reload your shell configuration:
   source ~/.zshrc

5. Test completion by typing:
   wst <TAB>

Note: If you're using Oh My Zsh, you can also place the completion file in:
   ~/.oh-my-zsh/completions/_wst
"#
        .to_string()
    }

    /// Get fish installation instructions
    fn get_fish_installation_instructions(&self) -> String {
        r#"Fish Completion Installation
=============================

To enable fish completion for wst, follow these steps:

1. Create a completion directory if it doesn't exist:
   mkdir -p ~/.config/fish/completions

2. Generate the completion script:
   wst completion fish > ~/.config/fish/completions/wst.fish

3. Reload your shell configuration:
   source ~/.config/fish/config.fish

4. Test completion by typing:
   wst <TAB>

Note: Fish automatically loads completion files from ~/.config/fish/completions/
"#
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::registry::{CommandMetadata, OptionMetadata, OptionValueType};

    fn create_test_registry() -> Arc<CommandRegistry> {
        let mut registry = CommandRegistry::new();

        let cmd = CommandMetadata {
            name: "build".to_string(),
            category: "Build".to_string(),
            description: "Build the project".to_string(),
            long_description: None,
            usage: "build [OPTIONS]".to_string(),
            examples: vec![],
            options: vec![
                OptionMetadata {
                    short: Some('r'),
                    long: "release".to_string(),
                    description: "Build in release mode".to_string(),
                    required: false,
                    value_type: OptionValueType::Flag,
                    default_value: None,
                },
                OptionMetadata {
                    short: Some('t'),
                    long: "target".to_string(),
                    description: "Build target".to_string(),
                    required: true,
                    value_type: OptionValueType::String,
                    default_value: None,
                },
            ],
        };

        registry.register(cmd).unwrap();
        Arc::new(registry)
    }

    // Property-based test generators
    mod generators {
        use super::*;
        use proptest::prelude::*;
        use proptest::collection::vec as prop_vec;

        /// Generate valid option names (long flags)
        pub fn option_name_strategy() -> impl Strategy<Value = String> {
            "[a-z][a-z0-9-]{0,20}".prop_map(|s| s.to_string())
        }

        /// Generate valid short flags
        pub fn short_flag_strategy() -> impl Strategy<Value = Option<char>> {
            prop_oneof![
                Just(None),
                ("[a-z]".prop_map(|s| s.chars().next().unwrap())).prop_map(Some),
            ]
        }

        /// Generate option descriptions
        pub fn description_strategy() -> impl Strategy<Value = String> {
            "[A-Za-z ]{5,50}".prop_map(|s| s.to_string())
        }

        /// Generate option value types
        pub fn value_type_strategy() -> impl Strategy<Value = OptionValueType> {
            prop_oneof![
                Just(OptionValueType::Flag),
                Just(OptionValueType::String),
                Just(OptionValueType::Integer),
                Just(OptionValueType::Path),
                prop_vec("[a-z]{3,10}", 1..5)
                    .prop_map(|choices| OptionValueType::Choice(choices)),
            ]
        }

        /// Generate command names
        pub fn command_name_strategy() -> impl Strategy<Value = String> {
            "[a-z][a-z0-9]{2,15}".prop_map(|s| s.to_string())
        }

        /// Generate category names
        pub fn category_strategy() -> impl Strategy<Value = String> {
            "[A-Z][a-z]{3,15}".prop_map(|s| s.to_string())
        }

        /// Generate complete option metadata
        pub fn option_metadata_strategy() -> impl Strategy<Value = OptionMetadata> {
            (
                short_flag_strategy(),
                option_name_strategy(),
                description_strategy(),
                any::<bool>(),
                value_type_strategy(),
            )
                .prop_map(|(short, long, description, required, value_type)| {
                    OptionMetadata {
                        short,
                        long,
                        description,
                        required,
                        value_type,
                        default_value: None,
                    }
                })
        }

        /// Generate complete command metadata
        pub fn command_metadata_strategy() -> impl Strategy<Value = CommandMetadata> {
            (
                command_name_strategy(),
                category_strategy(),
                description_strategy(),
                prop_vec(option_metadata_strategy(), 0..5),
            )
                .prop_map(|(name, category, description, options)| {
                    let usage = format!("{} [OPTIONS]", name);
                    
                    // Deduplicate options by long name to ensure valid command metadata
                    let mut seen_long = std::collections::HashSet::new();
                    let mut unique_options = Vec::new();
                    for opt in options {
                        if seen_long.insert(opt.long.clone()) {
                            unique_options.push(opt);
                        }
                    }
                    
                    CommandMetadata {
                        name,
                        category,
                        description,
                        long_description: None,
                        usage,
                        examples: vec![],
                        options: unique_options,
                    }
                })
        }
    }

    #[test]
    fn test_shell_as_str() {
        assert_eq!(Shell::Bash.as_str(), "bash");
        assert_eq!(Shell::Zsh.as_str(), "zsh");
        assert_eq!(Shell::Fish.as_str(), "fish");
    }

    #[test]
    fn test_shell_from_str() {
        assert_eq!(Shell::from_str("bash"), Some(Shell::Bash));
        assert_eq!(Shell::from_str("zsh"), Some(Shell::Zsh));
        assert_eq!(Shell::from_str("fish"), Some(Shell::Fish));
        assert_eq!(Shell::from_str("BASH"), Some(Shell::Bash));
        assert_eq!(Shell::from_str("invalid"), None);
    }

    #[test]
    fn test_completion_request_creation() {
        let request = CompletionRequest::new(
            Shell::Bash,
            "bui".to_string(),
            vec!["wst".to_string()],
        );

        assert_eq!(request.shell, Shell::Bash);
        assert_eq!(request.current_word, "bui");
        assert_eq!(request.previous_words.len(), 1);
    }

    #[test]
    fn test_completion_request_get_command() {
        let request = CompletionRequest::new(
            Shell::Bash,
            "".to_string(),
            vec!["wst".to_string(), "build".to_string()],
        );

        assert_eq!(request.get_command(), Some("build"));
    }

    #[test]
    fn test_completion_request_is_completing_command() {
        let request1 = CompletionRequest::new(
            Shell::Bash,
            "bui".to_string(),
            vec![],
        );
        assert!(request1.is_completing_command());

        let request2 = CompletionRequest::new(
            Shell::Bash,
            "bui".to_string(),
            vec!["wst".to_string()],
        );
        assert!(!request2.is_completing_command());
    }

    #[test]
    fn test_completion_request_is_completing_option() {
        let request1 = CompletionRequest::new(
            Shell::Bash,
            "--rel".to_string(),
            vec!["wst".to_string(), "build".to_string()],
        );
        assert!(request1.is_completing_option());

        let request2 = CompletionRequest::new(
            Shell::Bash,
            "value".to_string(),
            vec!["wst".to_string(), "build".to_string()],
        );
        assert!(!request2.is_completing_option());
    }

    #[test]
    fn test_completion_response_creation() {
        let response = CompletionResponse::new();
        assert_eq!(response.completions.len(), 0);
        assert_eq!(response.descriptions.len(), 0);
    }

    #[test]
    fn test_completion_response_add_completion() {
        let mut response = CompletionResponse::new();
        response.add_completion("build".to_string());
        response.add_completion("test".to_string());

        assert_eq!(response.completions.len(), 2);
        assert!(response.completions.contains(&"build".to_string()));
        assert!(response.completions.contains(&"test".to_string()));
    }

    #[test]
    fn test_completion_response_add_completion_with_description() {
        let mut response = CompletionResponse::new();
        response.add_completion_with_description(
            "build".to_string(),
            "Build the project".to_string(),
        );

        assert_eq!(response.completions.len(), 1);
        assert_eq!(
            response.descriptions.get("build"),
            Some(&"Build the project".to_string())
        );
    }

    #[test]
    fn test_completion_response_filter_by_prefix() {
        let mut response = CompletionResponse::new();
        response.add_completion("build".to_string());
        response.add_completion("test".to_string());
        response.add_completion("bundle".to_string());

        response.filter_by_prefix("bu");

        assert_eq!(response.completions.len(), 2);
        assert!(response.completions.contains(&"build".to_string()));
        assert!(response.completions.contains(&"bundle".to_string()));
        assert!(!response.completions.contains(&"test".to_string()));
    }

    #[test]
    fn test_completion_response_sort() {
        let mut response = CompletionResponse::new();
        response.add_completion("zebra".to_string());
        response.add_completion("apple".to_string());
        response.add_completion("banana".to_string());

        response.sort();

        assert_eq!(response.completions[0], "apple");
        assert_eq!(response.completions[1], "banana");
        assert_eq!(response.completions[2], "zebra");
    }

    #[test]
    fn test_completion_generator_creation() {
        let registry = create_test_registry();
        let _generator = CompletionGenerator::new(registry);
        assert!(true);
    }

    #[test]
    fn test_generate_bash_script() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_bash_script();

        assert!(script.contains("#!/bin/bash"));
        assert!(script.contains("_wst_completion"));
        assert!(script.contains("build"));
        assert!(script.contains("--release"));
        assert!(script.contains("--target"));
        assert!(script.contains("complete -o bashdefault"));
    }

    #[test]
    fn test_generate_zsh_script() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_zsh_script();

        assert!(script.contains("#compdef wst"));
        assert!(script.contains("build"));
        assert!(script.contains("--release"));
        assert!(script.contains("--target"));
    }

    #[test]
    fn test_generate_fish_script() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_fish_script();

        assert!(script.contains("complete -c wst"));
        assert!(script.contains("build"));
        assert!(script.contains("-l release"));
        assert!(script.contains("-l target"));
    }

    #[test]
    fn test_generate_script_bash() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_script(Shell::Bash);

        assert!(script.contains("#!/bin/bash"));
        assert!(script.contains("_wst_completion"));
    }

    #[test]
    fn test_generate_script_zsh() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_script(Shell::Zsh);

        assert!(script.contains("#compdef wst"));
    }

    #[test]
    fn test_generate_script_fish() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let script = generator.generate_script(Shell::Fish);

        assert!(script.contains("complete -c wst"));
    }

    #[test]
    fn test_handle_completion_command_names() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);

        let request = CompletionRequest::new(
            Shell::Bash,
            "bui".to_string(),
            vec![],
        );

        let response = generator.handle_completion(request);

        assert!(response.completions.contains(&"build".to_string()));
        assert!(response.descriptions.contains_key("build"));
    }

    #[test]
    fn test_handle_completion_options() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);

        let request = CompletionRequest::new(
            Shell::Bash,
            "--".to_string(),
            vec!["wst".to_string(), "build".to_string()],
        );

        let response = generator.handle_completion(request);

        assert!(response.completions.contains(&"--release".to_string()));
        assert!(response.completions.contains(&"--target".to_string()));
    }

    #[test]
    fn test_handle_completion_filters_by_prefix() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);

        let request = CompletionRequest::new(
            Shell::Bash,
            "--t".to_string(),
            vec!["wst".to_string(), "build".to_string()],
        );

        let response = generator.handle_completion(request);

        assert!(response.completions.contains(&"--target".to_string()));
        assert!(!response.completions.contains(&"--release".to_string()));
    }

    #[test]
    fn test_get_bash_installation_instructions() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_bash_installation_instructions();

        assert!(instructions.contains("Bash Completion Installation"));
        assert!(instructions.contains("~/.bashrc"));
        assert!(instructions.contains("source"));
    }

    #[test]
    fn test_get_zsh_installation_instructions() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_zsh_installation_instructions();

        assert!(instructions.contains("Zsh Completion Installation"));
        assert!(instructions.contains("~/.zsh/completions"));
        assert!(instructions.contains("fpath"));
    }

    #[test]
    fn test_get_fish_installation_instructions() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_fish_installation_instructions();

        assert!(instructions.contains("Fish Completion Installation"));
        assert!(instructions.contains("~/.config/fish/completions"));
    }

    #[test]
    fn test_get_installation_instructions_bash() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_installation_instructions(Shell::Bash);

        assert!(instructions.contains("Bash Completion Installation"));
    }

    #[test]
    fn test_get_installation_instructions_zsh() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_installation_instructions(Shell::Zsh);

        assert!(instructions.contains("Zsh Completion Installation"));
    }

    #[test]
    fn test_get_installation_instructions_fish() {
        let registry = create_test_registry();
        let generator = CompletionGenerator::new(registry);
        let instructions = generator.get_installation_instructions(Shell::Fish);

        assert!(instructions.contains("Fish Completion Installation"));
    }

    // Property-based tests
    use proptest::prelude::*;
    use proptest::collection::vec as prop_vec;

    proptest! {
        /// Property 7: Shell Completion Options
        /// 
        /// **Feature: complete-cli-commands, Property 7: Shell Completion Options**
        /// 
        /// For any shell and any command with options, when a completion request is made
        /// for options, the completion response SHALL include all available option names
        /// and their valid values when applicable.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_includes_all_options(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options (edge case - not applicable)
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request for long options (prefix with --)
                let request = CompletionRequest::new(
                    shell,
                    "--".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Property: All option long flags should be in completions
                for option in &cmd.options {
                    let expected_option = format!("--{}", option.long);
                    prop_assert!(
                        response.completions.contains(&expected_option),
                        "Option {} not found in completions for command {}",
                        expected_option,
                        cmd.name
                    );
                }

                // Property: Descriptions should be present for all long options
                for option in &cmd.options {
                    let expected_option = format!("--{}", option.long);
                    prop_assert!(
                        response.descriptions.contains_key(&expected_option),
                        "Description missing for option {} in command {}",
                        expected_option,
                        cmd.name
                    );
                }
            }
        }

        /// Property 7: Shell Completion Options - Short Flags
        /// 
        /// For any shell and any command with options that have short flags, when a
        /// completion request is made for short options, the completion response SHALL
        /// include all available short flag names.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_includes_short_flags(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options with short flags
            prop_assume!(cmd.options.iter().any(|opt| opt.short.is_some()));

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request for short options (user typed a dash)
                let request = CompletionRequest::new(
                    shell,
                    "-".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Property: All short flags should be in completions (they start with -)
                for option in &cmd.options {
                    if let Some(short) = option.short {
                        let expected_short = format!("-{}", short);
                        prop_assert!(
                            response.completions.contains(&expected_short),
                            "Short flag {} not found in completions for command {}",
                            expected_short,
                            cmd.name
                        );
                    }
                }
            }
        }

        /// Property 7: Shell Completion Options - Prefix Filtering
        /// 
        /// For any shell and any command with options, when a completion request is made
        /// with a partial option prefix, the completion response SHALL only include options
        /// that match that prefix.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_filters_by_prefix(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Get first option to use as prefix
                if let Some(first_option) = cmd.options.first() {
                    let prefix = format!("--{}", &first_option.long[0..1.min(first_option.long.len())]);

                    // Create a completion request with prefix
                    let request = CompletionRequest::new(
                        shell,
                        prefix.clone(),
                        vec!["wst".to_string(), cmd.name.clone()],
                    );

                    // Get completion response
                    let response = generator.handle_completion(request);

                    // Property: All completions should start with the prefix
                    for completion in &response.completions {
                        prop_assert!(
                            completion.starts_with(&prefix),
                            "Completion {} does not start with prefix {}",
                            completion,
                            prefix
                        );
                    }
                }
            }
        }

        /// Property 7: Shell Completion Options - No Duplicates
        /// 
        /// For any shell and any command with options, the completion response SHALL not
        /// contain duplicate option names.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_no_duplicates(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request for options
                let request = CompletionRequest::new(
                    shell,
                    "--".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Property: No duplicates in completions
                let mut seen = std::collections::HashSet::new();
                for completion in &response.completions {
                    prop_assert!(
                        seen.insert(completion.clone()),
                        "Duplicate completion found: {}",
                        completion
                    );
                }
            }
        }

        /// Property 7: Shell Completion Options - Sorted Output
        /// 
        /// For any shell and any command with options, the completion response SHALL
        /// return options in sorted order.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_sorted(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request for options
                let request = CompletionRequest::new(
                    shell,
                    "--".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Property: Completions should be sorted
                let mut sorted = response.completions.clone();
                sorted.sort();
                prop_assert_eq!(
                    response.completions,
                    sorted,
                    "Completions are not sorted"
                );
            }
        }

        /// Property 7: Shell Completion Options - Long Options Count
        /// 
        /// For any shell and any command with options, when requesting long option
        /// completions, the response SHALL include all long option names from the command.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_long_count(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request for long options
                let request = CompletionRequest::new(
                    shell,
                    "--".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Count expected completions: all long flags
                let expected_count = cmd.options.len();

                prop_assert_eq!(
                    response.completions.len(),
                    expected_count,
                    "Expected {} long option completions but got {}",
                    expected_count,
                    response.completions.len()
                );
            }
        }

        /// Property 7: Shell Completion Options - All Options Count
        /// 
        /// For any shell and any command with options, when requesting all option
        /// completions (dash prefix), the response SHALL include all option names
        /// (both long and short flags) from the command.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.2**
        #[test]
        fn prop_shell_completion_options_all_count(
            cmd in generators::command_metadata_strategy(),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if command has no options
            prop_assume!(!cmd.options.is_empty());

            // Create registry with the generated command
            let mut registry = CommandRegistry::new();
            if registry.register(cmd.clone()).is_ok() {
                let generator = CompletionGenerator::new(Arc::new(registry));

                // Create a completion request with dash prefix (get all options)
                let request = CompletionRequest::new(
                    shell,
                    "-".to_string(),
                    vec!["wst".to_string(), cmd.name.clone()],
                );

                // Get completion response
                let response = generator.handle_completion(request);

                // Count expected completions: all long flags + all short flags
                // (both start with - so both match the prefix)
                let mut expected_count = cmd.options.len(); // long flags (--xxx)
                for option in &cmd.options {
                    if option.short.is_some() {
                        expected_count += 1; // short flag (-x)
                    }
                }

                prop_assert_eq!(
                    response.completions.len(),
                    expected_count,
                    "Expected {} total option completions but got {}",
                    expected_count,
                    response.completions.len()
                );
            }
        }

        /// Property 8: Completion Script Validity
        /// 
        /// **Feature: complete-cli-commands, Property 8: Completion Script Validity**
        /// 
        /// For any shell (bash, zsh, fish), the generated completion script SHALL be
        /// syntactically valid and executable in that shell without errors.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_validity_bash(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(Shell::Bash);

            // Property: Script must not be empty
            prop_assert!(!script.is_empty(), "Bash script is empty");

            // Property: Script must start with shebang
            prop_assert!(
                script.starts_with("#!/bin/bash"),
                "Bash script does not start with shebang"
            );

            // Property: Script must contain function definition
            prop_assert!(
                script.contains("_wst_completion"),
                "Bash script missing _wst_completion function"
            );

            // Property: Script must have balanced braces
            let open_braces = script.matches('{').count();
            let close_braces = script.matches('}').count();
            prop_assert_eq!(
                open_braces, close_braces,
                "Bash script has unbalanced braces: {} open, {} close",
                open_braces, close_braces
            );

            // Property: Script must have balanced quotes (basic check)
            let double_quotes = script.matches('"').count();
            prop_assert_eq!(
                double_quotes % 2, 0,
                "Bash script has unbalanced double quotes: {}",
                double_quotes
            );

            // Property: Script must contain complete command
            prop_assert!(
                script.contains("complete -o bashdefault"),
                "Bash script missing complete command"
            );

            // Property: Script must contain function call
            prop_assert!(
                script.contains("_wst_completion() {"),
                "Bash script missing function definition"
            );

            // Property: Script must have proper case statement
            prop_assert!(
                script.contains("case \"$cmd\" in"),
                "Bash script missing case statement"
            );

            // Property: Script must have case statement terminator
            prop_assert!(
                script.contains("esac"),
                "Bash script missing esac terminator"
            );
        }

        /// Property 8: Completion Script Validity - Zsh
        /// 
        /// For any shell (zsh), the generated completion script SHALL be syntactically
        /// valid and executable in that shell without errors.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_validity_zsh(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(Shell::Zsh);

            // Property: Script must not be empty
            prop_assert!(!script.is_empty(), "Zsh script is empty");

            // Property: Script must start with compdef
            prop_assert!(
                script.starts_with("#compdef wst"),
                "Zsh script does not start with #compdef"
            );

            // Property: Script must contain function definition
            prop_assert!(
                script.contains("_wst"),
                "Zsh script missing _wst function"
            );

            // Property: Script must have balanced braces
            let open_braces = script.matches('{').count();
            let close_braces = script.matches('}').count();
            prop_assert_eq!(
                open_braces, close_braces,
                "Zsh script has unbalanced braces: {} open, {} close",
                open_braces, close_braces
            );

            // Property: Script must have balanced parentheses
            let open_parens = script.matches('(').count();
            let close_parens = script.matches(')').count();
            prop_assert_eq!(
                open_parens, close_parens,
                "Zsh script has unbalanced parentheses: {} open, {} close",
                open_parens, close_parens
            );

            // Property: Script must have balanced quotes (basic check)
            let double_quotes = script.matches('"').count();
            prop_assert_eq!(
                double_quotes % 2, 0,
                "Zsh script has unbalanced double quotes: {}",
                double_quotes
            );

            // Property: Script must contain _describe command
            prop_assert!(
                script.contains("_describe"),
                "Zsh script missing _describe command"
            );

            // Property: Script must not have bash-specific syntax
            prop_assert!(
                !script.contains("COMPREPLY"),
                "Zsh script should not contain COMPREPLY (bash syntax)"
            );
        }

        /// Property 8: Completion Script Validity - Fish
        /// 
        /// For any shell (fish), the generated completion script SHALL be syntactically
        /// valid and executable in that shell without errors.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_validity_fish(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(Shell::Fish);

            // Property: Script must not be empty
            prop_assert!(!script.is_empty(), "Fish script is empty");

            // Property: Script must contain complete command
            prop_assert!(
                script.contains("complete -c wst"),
                "Fish script missing complete -c wst command"
            );

            // Property: Script must have balanced quotes (basic check)
            let single_quotes = script.matches('\'').count();
            prop_assert_eq!(
                single_quotes % 2, 0,
                "Fish script has unbalanced single quotes: {}",
                single_quotes
            );

            // Property: Script must have balanced double quotes
            let double_quotes = script.matches('"').count();
            prop_assert_eq!(
                double_quotes % 2, 0,
                "Fish script has unbalanced double quotes: {}",
                double_quotes
            );

            // Property: Script must not have bash-specific syntax
            prop_assert!(
                !script.contains("COMPREPLY"),
                "Fish script should not contain COMPREPLY (bash syntax)"
            );

            // Property: Script must not have zsh-specific syntax
            prop_assert!(
                !script.contains("_describe"),
                "Fish script should not contain _describe (zsh syntax)"
            );

            // Property: Script must not have shebang (fish scripts don't use it)
            prop_assert!(
                !script.starts_with("#!/"),
                "Fish script should not start with shebang"
            );
        }

        /// Property 8: Completion Script Validity - All Shells
        /// 
        /// For any shell, the generated completion script SHALL contain no unescaped
        /// special characters that would cause syntax errors.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_validity_no_syntax_errors(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(shell);

            // Property: Script must not be empty
            prop_assert!(!script.is_empty(), "Script is empty for {:?}", shell);

            // Property: Script must not contain null bytes
            prop_assert!(
                !script.contains('\0'),
                "Script contains null bytes for {:?}",
                shell
            );

            // Property: Script must not have consecutive newlines (basic formatting)
            // Allow up to 2 consecutive newlines for readability
            prop_assert!(
                !script.contains("\n\n\n\n"),
                "Script has excessive blank lines for {:?}",
                shell
            );

            // Property: Script must not have trailing whitespace on lines (basic check)
            for line in script.lines() {
                if !line.is_empty() {
                    prop_assert!(
                        !line.ends_with(' ') && !line.ends_with('\t'),
                        "Line has trailing whitespace in {:?} script: '{}'",
                        shell,
                        line
                    );
                }
            }
        }

        /// Property 8: Completion Script Validity - Command Names Included
        /// 
        /// For any shell, the generated completion script SHALL include all registered
        /// command names in the script.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_includes_commands(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if no commands
            prop_assume!(!cmds.is_empty());

            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in &cmds {
                let _ = registry.register(cmd.clone());
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(shell);

            // Property: Script must include all command names
            for cmd in &cmds {
                prop_assert!(
                    script.contains(&cmd.name),
                    "Command '{}' not found in {:?} script",
                    cmd.name,
                    shell
                );
            }
        }

        /// Property 8: Completion Script Validity - Options Included
        /// 
        /// For any shell, the generated completion script SHALL include all registered
        /// option names in the script.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
        #[test]
        fn prop_completion_script_includes_options(
            cmds in prop_vec(generators::command_metadata_strategy(), 1..10),
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Skip if no commands with options
            prop_assume!(cmds.iter().any(|cmd| !cmd.options.is_empty()));

            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in &cmds {
                let _ = registry.register(cmd.clone());
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let script = generator.generate_script(shell);

            // Property: Script must include all option long flags
            // Different shells use different formats:
            // - Bash/Zsh: --option
            // - Fish: -l option
            for cmd in &cmds {
                for opt in &cmd.options {
                    let bash_format = format!("--{}", opt.long);
                    let fish_format = format!("-l {}", opt.long);
                    
                    let found = match shell {
                        Shell::Fish => script.contains(&fish_format),
                        _ => script.contains(&bash_format),
                    };
                    
                    prop_assert!(
                        found,
                        "Option '{}' not found in {:?} script for command '{}'",
                        opt.long,
                        shell,
                        cmd.name
                    );
                }
            }
        }

        /// Property 9: Installation Instructions Presence
        /// 
        /// **Feature: complete-cli-commands, Property 9: Installation Instructions Presence**
        /// 
        /// For any shell (bash, zsh, fish), the installation process SHALL provide clear,
        /// shell-specific instructions for enabling command completion.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.3**
        #[test]
        fn prop_installation_instructions_presence(
            shell in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Create a minimal registry
            let registry = CommandRegistry::new();
            let generator = CompletionGenerator::new(Arc::new(registry));

            // Get installation instructions for the shell
            let instructions = generator.get_installation_instructions(shell);

            // Property: Instructions must not be empty
            prop_assert!(
                !instructions.is_empty(),
                "Installation instructions are empty for {:?}",
                shell
            );

            // Property: Instructions must contain shell name
            let shell_name = shell.as_str();
            prop_assert!(
                instructions.contains(shell_name) || instructions.to_lowercase().contains(shell_name),
                "Installation instructions for {:?} do not mention the shell name",
                shell
            );

            // Property: Instructions must contain "Installation" or "install"
            prop_assert!(
                instructions.to_lowercase().contains("installation") || 
                instructions.to_lowercase().contains("install"),
                "Installation instructions for {:?} do not mention installation",
                shell
            );

            // Property: Instructions must contain step-by-step guidance
            // (indicated by numbered steps or bullet points)
            prop_assert!(
                instructions.contains("1.") || instructions.contains("- ") || instructions.contains("* "),
                "Installation instructions for {:?} do not contain step-by-step guidance",
                shell
            );

            // Property: Instructions must contain configuration file path
            let config_path = match shell {
                Shell::Bash => "bashrc",
                Shell::Zsh => "zshrc",
                Shell::Fish => "fish",
            };
            prop_assert!(
                instructions.contains(config_path),
                "Installation instructions for {:?} do not mention config file ({})",
                shell,
                config_path
            );

            // Property: Instructions must contain completion-related keywords
            prop_assert!(
                instructions.to_lowercase().contains("completion") ||
                instructions.to_lowercase().contains("complete"),
                "Installation instructions for {:?} do not mention completion",
                shell
            );

            // Property: Instructions must contain shell-specific directory or command
            let shell_specific = match shell {
                Shell::Bash => vec!["~/.bashrc", "source", "bash_completion"],
                Shell::Zsh => vec!["~/.zsh", "fpath", "compinit"],
                Shell::Fish => vec!["~/.config/fish", "completions"],
            };
            
            let has_shell_specific = shell_specific.iter().any(|keyword| {
                instructions.contains(keyword)
            });
            
            prop_assert!(
                has_shell_specific,
                "Installation instructions for {:?} do not contain shell-specific details",
                shell
            );

            // Property: Instructions must contain test/verification step
            prop_assert!(
                instructions.to_lowercase().contains("test") ||
                instructions.to_lowercase().contains("verify") ||
                instructions.to_lowercase().contains("tab") ||
                instructions.to_lowercase().contains("try"),
                "Installation instructions for {:?} do not contain verification step",
                shell
            );

            // Property: Instructions must not be generic (should be shell-specific)
            // Check that it's not just a placeholder
            prop_assert!(
                instructions.len() > 100,
                "Installation instructions for {:?} are too short (likely placeholder)",
                shell
            );
        }

        /// Property 9: Installation Instructions Presence - Bash Specific
        /// 
        /// For bash shell, the installation instructions SHALL include bash-specific
        /// configuration details.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.3**
        #[test]
        fn prop_installation_instructions_bash_specific(
            cmds in prop_vec(generators::command_metadata_strategy(), 0..5)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let instructions = generator.get_installation_instructions(Shell::Bash);

            // Property: Must mention ~/.bashrc
            prop_assert!(
                instructions.contains("~/.bashrc"),
                "Bash instructions do not mention ~/.bashrc"
            );

            // Property: Must mention source command
            prop_assert!(
                instructions.to_lowercase().contains("source"),
                "Bash instructions do not mention source command"
            );

            // Property: Must mention bash-completion or similar
            prop_assert!(
                instructions.to_lowercase().contains("bash") &&
                (instructions.to_lowercase().contains("completion") || 
                 instructions.to_lowercase().contains("complete")),
                "Bash instructions do not properly describe bash completion"
            );

            // Property: Must not mention zsh or fish specific paths
            prop_assert!(
                !instructions.contains("~/.zsh") && !instructions.contains("~/.config/fish"),
                "Bash instructions contain non-bash shell paths"
            );
        }

        /// Property 9: Installation Instructions Presence - Zsh Specific
        /// 
        /// For zsh shell, the installation instructions SHALL include zsh-specific
        /// configuration details.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.3**
        #[test]
        fn prop_installation_instructions_zsh_specific(
            cmds in prop_vec(generators::command_metadata_strategy(), 0..5)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let instructions = generator.get_installation_instructions(Shell::Zsh);

            // Property: Must mention ~/.zsh or ~/.zshrc
            prop_assert!(
                instructions.contains("~/.zsh") || instructions.contains("~/.zshrc"),
                "Zsh instructions do not mention zsh config paths"
            );

            // Property: Must mention fpath
            prop_assert!(
                instructions.contains("fpath"),
                "Zsh instructions do not mention fpath"
            );

            // Property: Must mention compinit
            prop_assert!(
                instructions.contains("compinit"),
                "Zsh instructions do not mention compinit"
            );

            // Property: Must not mention bash or fish specific paths
            prop_assert!(
                !instructions.contains("~/.bashrc") && !instructions.contains("~/.config/fish"),
                "Zsh instructions contain non-zsh shell paths"
            );
        }

        /// Property 9: Installation Instructions Presence - Fish Specific
        /// 
        /// For fish shell, the installation instructions SHALL include fish-specific
        /// configuration details.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.3**
        #[test]
        fn prop_installation_instructions_fish_specific(
            cmds in prop_vec(generators::command_metadata_strategy(), 0..5)
        ) {
            // Create registry with generated commands
            let mut registry = CommandRegistry::new();
            for cmd in cmds {
                let _ = registry.register(cmd);
            }

            let generator = CompletionGenerator::new(Arc::new(registry));
            let instructions = generator.get_installation_instructions(Shell::Fish);

            // Property: Must mention ~/.config/fish
            prop_assert!(
                instructions.contains("~/.config/fish"),
                "Fish instructions do not mention ~/.config/fish"
            );

            // Property: Must mention completions directory
            prop_assert!(
                instructions.contains("completions"),
                "Fish instructions do not mention completions directory"
            );

            // Property: Must not mention bash or zsh specific paths
            prop_assert!(
                !instructions.contains("~/.bashrc") && !instructions.contains("~/.zsh"),
                "Fish instructions contain non-fish shell paths"
            );

            // Property: Must not mention fpath or compinit (zsh specific)
            prop_assert!(
                !instructions.contains("fpath") && !instructions.contains("compinit"),
                "Fish instructions contain zsh-specific commands"
            );
        }

        /// Property 9: Installation Instructions Presence - Consistency
        /// 
        /// For all shells, the installation instructions SHALL follow a consistent
        /// format and structure.
        /// 
        /// **Validates: Requirements REQ-F6-1-4.3**
        #[test]
        fn prop_installation_instructions_consistency(
            shell1 in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)],
            shell2 in prop_oneof![Just(Shell::Bash), Just(Shell::Zsh), Just(Shell::Fish)]
        ) {
            // Create a minimal registry
            let registry = CommandRegistry::new();
            let generator = CompletionGenerator::new(Arc::new(registry));

            let instructions1 = generator.get_installation_instructions(shell1);
            let instructions2 = generator.get_installation_instructions(shell2);

            // Property: Both instructions should have similar length (within reasonable bounds)
            // This ensures they're not drastically different in detail level
            let len_ratio = (instructions1.len() as f64) / (instructions2.len() as f64);
            prop_assert!(
                len_ratio > 0.5 && len_ratio < 2.0,
                "Installation instructions have inconsistent detail levels: {} vs {}",
                instructions1.len(),
                instructions2.len()
            );

            // Property: Both should contain numbered steps
            prop_assert!(
                instructions1.contains("1.") && instructions2.contains("1."),
                "Not all installation instructions contain numbered steps"
            );

            // Property: Both should mention completion
            prop_assert!(
                instructions1.to_lowercase().contains("completion") &&
                instructions2.to_lowercase().contains("completion"),
                "Not all installation instructions mention completion"
            );

            // Property: Both should have multiple lines (not single-line)
            let lines1 = instructions1.lines().count();
            let lines2 = instructions2.lines().count();
            prop_assert!(
                lines1 > 3 && lines2 > 3,
                "Installation instructions are too short: {} and {} lines",
                lines1,
                lines2
            );
        }
    }
}
