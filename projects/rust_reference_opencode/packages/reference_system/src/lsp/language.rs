// Language Extensions - File extension to language ID mapping
// Translated from: packages/opencode/src/lsp/language.ts

use std::collections::HashMap;

lazy_static::lazy_static! {
    /// Mapping of file extensions to LSP language identifiers
    pub static ref LANGUAGE_EXTENSIONS: HashMap<&'static str, &'static str> = {
        let mut map = HashMap::new();
        map.insert(".abap", "abap");
        map.insert(".bat", "bat");
        map.insert(".bib", "bibtex");
        map.insert(".bibtex", "bibtex");
        map.insert(".clj", "clojure");
        map.insert(".cljs", "clojure");
        map.insert(".cljc", "clojure");
        map.insert(".edn", "clojure");
        map.insert(".coffee", "coffeescript");
        map.insert(".c", "c");
        map.insert(".cpp", "cpp");
        map.insert(".cxx", "cpp");
        map.insert(".cc", "cpp");
        map.insert(".c++", "cpp");
        map.insert(".cs", "csharp");
        map.insert(".css", "css");
        map.insert(".d", "d");
        map.insert(".pas", "pascal");
        map.insert(".pascal", "pascal");
        map.insert(".diff", "diff");
        map.insert(".patch", "diff");
        map.insert(".dart", "dart");
        map.insert(".dockerfile", "dockerfile");
        map.insert(".ex", "elixir");
        map.insert(".exs", "elixir");
        map.insert(".erl", "erlang");
        map.insert(".ets", "typescript");
        map.insert(".hrl", "erlang");
        map.insert(".fs", "fsharp");
        map.insert(".fsi", "fsharp");
        map.insert(".fsx", "fsharp");
        map.insert(".fsscript", "fsharp");
        map.insert(".gitcommit", "git-commit");
        map.insert(".gitrebase", "git-rebase");
        map.insert(".go", "go");
        map.insert(".groovy", "groovy");
        map.insert(".gleam", "gleam");
        map.insert(".hbs", "handlebars");
        map.insert(".handlebars", "handlebars");
        map.insert(".hs", "haskell");
        map.insert(".lhs", "haskell");
        map.insert(".html", "html");
        map.insert(".htm", "html");
        map.insert(".ini", "ini");
        map.insert(".java", "java");
        map.insert(".js", "javascript");
        map.insert(".jsx", "javascriptreact");
        map.insert(".json", "json");
        map.insert(".tex", "latex");
        map.insert(".latex", "latex");
        map.insert(".less", "less");
        map.insert(".lua", "lua");
        map.insert(".makefile", "makefile");
        map.insert("makefile", "makefile");
        map.insert(".md", "markdown");
        map.insert(".markdown", "markdown");
        map.insert(".m", "objective-c");
        map.insert(".mm", "objective-cpp");
        map.insert(".pl", "perl");
        map.insert(".pm", "perl");
        map.insert(".pm6", "perl6");
        map.insert(".php", "php");
        map.insert(".ps1", "powershell");
        map.insert(".psm1", "powershell");
        map.insert(".pug", "jade");
        map.insert(".jade", "jade");
        map.insert(".py", "python");
        map.insert(".r", "r");
        map.insert(".cshtml", "razor");
        map.insert(".razor", "razor");
        map.insert(".rb", "ruby");
        map.insert(".rake", "ruby");
        map.insert(".gemspec", "ruby");
        map.insert(".ru", "ruby");
        map.insert(".erb", "erb");
        map.insert(".html.erb", "erb");
        map.insert(".js.erb", "erb");
        map.insert(".css.erb", "erb");
        map.insert(".json.erb", "erb");
        map.insert(".rs", "rust");
        map.insert(".scss", "scss");
        map.insert(".sass", "sass");
        map.insert(".scala", "scala");
        map.insert(".shader", "shaderlab");
        map.insert(".sh", "shellscript");
        map.insert(".bash", "shellscript");
        map.insert(".zsh", "shellscript");
        map.insert(".ksh", "shellscript");
        map.insert(".sql", "sql");
        map.insert(".svelte", "svelte");
        map.insert(".swift", "swift");
        map.insert(".ts", "typescript");
        map.insert(".tsx", "typescriptreact");
        map.insert(".mts", "typescript");
        map.insert(".cts", "typescript");
        map.insert(".mtsx", "typescriptreact");
        map.insert(".ctsx", "typescriptreact");
        map.insert(".xml", "xml");
        map.insert(".xsl", "xsl");
        map.insert(".yaml", "yaml");
        map.insert(".yml", "yaml");
        map.insert(".mjs", "javascript");
        map.insert(".cjs", "javascript");
        map.insert(".vue", "vue");
        map.insert(".zig", "zig");
        map.insert(".zon", "zig");
        map.insert(".astro", "astro");
        map.insert(".ml", "ocaml");
        map.insert(".mli", "ocaml");
        map.insert(".tf", "terraform");
        map.insert(".tfvars", "terraform-vars");
        map.insert(".hcl", "hcl");
        map.insert(".nix", "nix");
        map.insert(".typ", "typst");
        map.insert(".typc", "typst");
        map
    };
}

/// Get the language ID for a file extension
///
/// # Arguments
/// * `extension` - The file extension including the dot (e.g., ".rs", ".py")
///
/// # Returns
/// The language ID, or "plaintext" if the extension is not recognized
pub fn get_language_id(extension: &str) -> &'static str {
    LANGUAGE_EXTENSIONS.get(extension).copied().unwrap_or("plaintext")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_common_extensions() {
        assert_eq!(get_language_id(".rs"), "rust");
        assert_eq!(get_language_id(".py"), "python");
        assert_eq!(get_language_id(".ts"), "typescript");
        assert_eq!(get_language_id(".tsx"), "typescriptreact");
        assert_eq!(get_language_id(".go"), "go");
        assert_eq!(get_language_id(".java"), "java");
    }

    #[test]
    fn test_unknown_extension() {
        assert_eq!(get_language_id(".unknown"), "plaintext");
        assert_eq!(get_language_id(""), "plaintext");
    }

    #[test]
    fn test_javascript_variants() {
        assert_eq!(get_language_id(".js"), "javascript");
        assert_eq!(get_language_id(".jsx"), "javascriptreact");
        assert_eq!(get_language_id(".mjs"), "javascript");
        assert_eq!(get_language_id(".cjs"), "javascript");
    }

    #[test]
    fn test_shell_variants() {
        assert_eq!(get_language_id(".sh"), "shellscript");
        assert_eq!(get_language_id(".bash"), "shellscript");
        assert_eq!(get_language_id(".zsh"), "shellscript");
    }
}
