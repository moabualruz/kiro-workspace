use std::env;

pub mod flag {
    fn truthy(key: &str) -> bool {
        env::var(key)
            .map(|v| v.to_lowercase())
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false)
    }

    fn number(key: &str) -> Option<i64> {
        env::var(key).ok().and_then(|v| {
            v.parse::<i64>().ok().filter(|&n| n > 0)
        })
    }

    pub fn opencode_auto_share() -> bool {
        truthy("OPENCODE_AUTO_SHARE")
    }

    pub fn opencode_git_bash_path() -> Option<String> {
        env::var("OPENCODE_GIT_BASH_PATH").ok()
    }

    pub fn opencode_config() -> Option<String> {
        env::var("OPENCODE_CONFIG").ok()
    }

    pub fn opencode_config_dir() -> Option<String> {
        env::var("OPENCODE_CONFIG_DIR").ok()
    }

    pub fn opencode_config_content() -> Option<String> {
        env::var("OPENCODE_CONFIG_CONTENT").ok()
    }

    pub fn opencode_disable_autoupdate() -> bool {
        truthy("OPENCODE_DISABLE_AUTOUPDATE")
    }

    pub fn opencode_disable_prune() -> bool {
        truthy("OPENCODE_DISABLE_PRUNE")
    }

    pub fn opencode_disable_terminal_title() -> bool {
        truthy("OPENCODE_DISABLE_TERMINAL_TITLE")
    }

    pub fn opencode_permission() -> Option<String> {
        env::var("OPENCODE_PERMISSION").ok()
    }

    pub fn opencode_disable_default_plugins() -> bool {
        truthy("OPENCODE_DISABLE_DEFAULT_PLUGINS")
    }

    pub fn opencode_disable_lsp_download() -> bool {
        truthy("OPENCODE_DISABLE_LSP_DOWNLOAD")
    }

    pub fn opencode_enable_experimental_models() -> bool {
        truthy("OPENCODE_ENABLE_EXPERIMENTAL_MODELS")
    }

    pub fn opencode_disable_autocompact() -> bool {
        truthy("OPENCODE_DISABLE_AUTOCOMPACT")
    }

    pub fn opencode_disable_models_fetch() -> bool {
        truthy("OPENCODE_DISABLE_MODELS_FETCH")
    }

    pub fn opencode_fake_vcs() -> Option<String> {
        env::var("OPENCODE_FAKE_VCS").ok()
    }

    pub fn opencode_client() -> String {
        env::var("OPENCODE_CLIENT").unwrap_or_else(|_| "cli".to_string())
    }

    // Experimental
    pub fn opencode_experimental() -> bool {
        truthy("OPENCODE_EXPERIMENTAL")
    }

    pub fn opencode_experimental_filewatcher() -> bool {
        truthy("OPENCODE_EXPERIMENTAL_FILEWATCHER")
    }

    pub fn opencode_experimental_disable_filewatcher() -> bool {
        truthy("OPENCODE_EXPERIMENTAL_DISABLE_FILEWATCHER")
    }

    pub fn opencode_experimental_icon_discovery() -> bool {
        opencode_experimental() || truthy("OPENCODE_EXPERIMENTAL_ICON_DISCOVERY")
    }

    pub fn opencode_experimental_disable_copy_on_select() -> bool {
        truthy("OPENCODE_EXPERIMENTAL_DISABLE_COPY_ON_SELECT")
    }

    pub fn opencode_enable_exa() -> bool {
        truthy("OPENCODE_ENABLE_EXA") || opencode_experimental() || truthy("OPENCODE_EXPERIMENTAL_EXA")
    }

    pub fn opencode_experimental_bash_max_output_length() -> Option<i64> {
        number("OPENCODE_EXPERIMENTAL_BASH_MAX_OUTPUT_LENGTH")
    }

    pub fn opencode_experimental_bash_default_timeout_ms() -> Option<i64> {
        number("OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS")
    }

    pub fn opencode_experimental_output_token_max() -> Option<i64> {
        number("OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX")
    }

    pub fn opencode_experimental_oxfmt() -> bool {
        opencode_experimental() || truthy("OPENCODE_EXPERIMENTAL_OXFMT")
    }

    pub fn opencode_experimental_lsp_ty() -> bool {
        truthy("OPENCODE_EXPERIMENTAL_LSP_TY")
    }

    pub fn opencode_experimental_lsp_tool() -> bool {
        opencode_experimental() || truthy("OPENCODE_EXPERIMENTAL_LSP_TOOL")
    }
}
