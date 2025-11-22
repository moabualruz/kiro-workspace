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
