// LSP Server - Language Server Protocol server definitions and management
// Translated from: packages/opencode/src/lsp/server.ts

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::env;
use tokio::process::Command;

use crate::flag::flag::Flag;
use crate::global::Global;
use crate::project::instance::Instance;
use crate::util::archive::Archive;
use crate::util::filesystem::Filesystem;
use crate::util::log::Log;

pub mod lsp_server {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("lsp.server");
    }

    /// Handle returned when spawning an LSP server
    pub struct Handle {
        pub process: Child,
        pub initialization: Option<HashMap<String, serde_json::Value>>,
    }

    /// Root function type - determines project root for a given file
    pub type RootFunction = Box<dyn Fn(&str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<String>> + Send>> + Send + Sync>;

    /// LSP Server information
    pub struct Info {
        pub id: &'static str,
        pub extensions: Vec<&'static str>,
        pub global: bool,
        pub root: RootFunction,
        pub spawn: Box<dyn Fn(&str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<Handle>> + Send>> + Send + Sync>,
    }

    /// Find nearest project root based on file patterns
    ///
    /// # Arguments
    /// * `include_patterns` - Patterns to search for (e.g., ["package.json", "Cargo.toml"])
    /// * `exclude_patterns` - Patterns that exclude a directory from consideration
    pub fn nearest_root(
        include_patterns: Vec<&'static str>,
        exclude_patterns: Option<Vec<&'static str>>,
    ) -> RootFunction {
        Box::new(move |file: &str| {
            let include = include_patterns.clone();
            let exclude = exclude_patterns.clone();
            let file_owned = file.to_string();

            Box::pin(async move {
                let file_path = Path::new(&file_owned);
                let start_dir = file_path.parent()?.to_string_lossy().to_string();
                let stop_dir = Instance::directory();

                // Check exclude patterns first
                if let Some(ref excludes) = exclude {
                    for pattern in excludes {
                        let mut current = start_dir.clone();
                        loop {
                            let candidate = Path::new(&current).join(pattern);
                            if candidate.exists() {
                                return None;
                            }
                            if current == stop_dir || Path::new(&current).parent().is_none() {
                                break;
                            }
                            current = Path::new(&current)
                                .parent()?
                                .to_string_lossy()
                                .to_string();
                        }
                    }
                }

                // Search for include patterns
                for pattern in &include {
                    let mut current = start_dir.clone();
                    loop {
                        let candidate = Path::new(&current).join(pattern);
                        if candidate.exists() {
                            return Some(current);
                        }
                        if current == stop_dir || Path::new(&current).parent().is_none() {
                            break;
                        }
                        current = Path::new(&current)
                            .parent()?
                            .to_string_lossy()
                            .to_string();
                    }
                }

                // Default to instance directory
                Some(stop_dir)
            })
        })
    }

    /// Helper to find binary in PATH with additional search paths
    fn which_with_path(name: &str, extra_path: Option<&str>) -> Option<PathBuf> {
        let path_var = env::var("PATH").unwrap_or_default();
        let search_path = if let Some(extra) = extra_path {
            format!("{}:{}", path_var, extra)
        } else {
            path_var
        };

        for dir in env::split_paths(&search_path) {
            let candidate = dir.join(name);
            if candidate.exists() {
                return Some(candidate);
            }
            // Try with .exe on Windows
            #[cfg(target_os = "windows")]
            {
                let exe_candidate = dir.join(format!("{}.exe", name));
                if exe_candidate.exists() {
                    return Some(exe_candidate);
                }
            }
        }
        None
    }

    /// Helper to spawn a process
    fn spawn_process(
        cmd: &str,
        args: &[&str],
        cwd: &str,
        env_vars: Option<HashMap<String, String>>,
    ) -> std::io::Result<Child> {
        let mut command = std::process::Command::new(cmd);
        command
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Some(vars) = env_vars {
            for (key, value) in vars {
                command.env(key, value);
            }
        }

        command.spawn()
    }

    // ========================================
    // LSP Server Definitions
    // ========================================

    /// Deno LSP server
    pub fn deno() -> Info {
        Info {
            id: "deno",
            extensions: vec![".ts", ".tsx", ".js", ".jsx", ".mjs"],
            global: false,
            root: Box::new(|file: &str| {
                let file_owned = file.to_string();
                Box::pin(async move {
                    let file_path = Path::new(&file_owned);
                    let start_dir = file_path.parent()?.to_string_lossy().to_string();
                    let stop_dir = Instance::directory();

                    // Look for deno.json or deno.jsonc
                    for pattern in &["deno.json", "deno.jsonc"] {
                        let mut current = start_dir.clone();
                        loop {
                            let candidate = Path::new(&current).join(pattern);
                            if candidate.exists() {
                                return Some(current);
                            }
                            if current == stop_dir || Path::new(&current).parent().is_none() {
                                break;
                            }
                            current = Path::new(&current)
                                .parent()?
                                .to_string_lossy()
                                .to_string();
                        }
                    }
                    None
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let deno = which_with_path("deno", None)?;
                    let process = spawn_process(
                        deno.to_str()?,
                        &["lsp"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// TypeScript LSP server
    pub fn typescript() -> Info {
        Info {
            id: "typescript",
            extensions: vec![".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                Some(vec!["deno.json", "deno.jsonc"]),
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    // Try to find typescript-language-server
                    let tls = which_with_path("typescript-language-server", None)?;
                    let process = spawn_process(
                        tls.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Vue LSP server
    pub fn vue() -> Info {
        Info {
            id: "vue",
            extensions: vec![".vue"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let vls = which_with_path("vue-language-server", None)?;
                    let process = spawn_process(
                        vls.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// ESLint LSP server
    pub fn eslint() -> Info {
        Info {
            id: "eslint",
            extensions: vec![".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts", ".vue"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    // ESLint server requires special setup
                    LOG.info("spawning eslint server", serde_json::json!({}));
                    None // Complex setup required - placeholder
                })
            }),
        }
    }

    /// Oxlint LSP server
    pub fn oxlint() -> Info {
        Info {
            id: "oxlint",
            extensions: vec![".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts", ".vue", ".astro", ".svelte"],
            global: false,
            root: nearest_root(
                vec![".oxlintrc.json", "package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock", "package.json"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    // Try oxlint --lsp first
                    if let Some(oxlint) = which_with_path("oxlint", None) {
                        let process = spawn_process(
                            oxlint.to_str()?,
                            &["--lsp"],
                            &root_owned,
                            None,
                        ).ok()?;
                        return Some(Handle {
                            process,
                            initialization: None,
                        });
                    }
                    // Try oxc_language_server
                    if let Some(server) = which_with_path("oxc_language_server", None) {
                        let process = spawn_process(
                            server.to_str()?,
                            &[],
                            &root_owned,
                            None,
                        ).ok()?;
                        return Some(Handle {
                            process,
                            initialization: None,
                        });
                    }
                    LOG.info("oxlint not found, please install oxlint", serde_json::json!({}));
                    None
                })
            }),
        }
    }

    /// Biome LSP server
    pub fn biome() -> Info {
        Info {
            id: "biome",
            extensions: vec![
                ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts",
                ".json", ".jsonc", ".vue", ".astro", ".svelte", ".css", ".graphql", ".gql", ".html",
            ],
            global: false,
            root: nearest_root(
                vec!["biome.json", "biome.jsonc", "package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let biome = which_with_path("biome", None)?;
                    let process = spawn_process(
                        biome.to_str()?,
                        &["lsp-proxy", "--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Go (gopls) LSP server
    pub fn gopls() -> Info {
        Info {
            id: "gopls",
            extensions: vec![".go"],
            global: false,
            root: Box::new(|file: &str| {
                let file_owned = file.to_string();
                Box::pin(async move {
                    // Check for go.work first
                    let work_root = {
                        let file_path = Path::new(&file_owned);
                        let start_dir = file_path.parent()?.to_string_lossy().to_string();
                        let stop_dir = Instance::directory();
                        let mut current = start_dir.clone();
                        let mut found = None;
                        loop {
                            let candidate = Path::new(&current).join("go.work");
                            if candidate.exists() {
                                found = Some(current.clone());
                                break;
                            }
                            if current == stop_dir || Path::new(&current).parent().is_none() {
                                break;
                            }
                            current = Path::new(&current)
                                .parent()?
                                .to_string_lossy()
                                .to_string();
                        }
                        found
                    };
                    if work_root.is_some() {
                        return work_root;
                    }

                    // Fall back to go.mod or go.sum
                    let file_path = Path::new(&file_owned);
                    let start_dir = file_path.parent()?.to_string_lossy().to_string();
                    let stop_dir = Instance::directory();

                    for pattern in &["go.mod", "go.sum"] {
                        let mut current = start_dir.clone();
                        loop {
                            let candidate = Path::new(&current).join(pattern);
                            if candidate.exists() {
                                return Some(current);
                            }
                            if current == stop_dir || Path::new(&current).parent().is_none() {
                                break;
                            }
                            current = Path::new(&current)
                                .parent()?
                                .to_string_lossy()
                                .to_string();
                        }
                    }
                    Some(stop_dir)
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let gopls = which_with_path("gopls", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        gopls.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Rubocop (Ruby) LSP server
    pub fn rubocop() -> Info {
        Info {
            id: "ruby-lsp",
            extensions: vec![".rb", ".rake", ".gemspec", ".ru"],
            global: false,
            root: nearest_root(vec!["Gemfile"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let rubocop = which_with_path("rubocop", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        rubocop.to_str()?,
                        &["--lsp"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Ty (Python) LSP server - experimental
    pub fn ty() -> Info {
        Info {
            id: "ty",
            extensions: vec![".py", ".pyi"],
            global: false,
            root: nearest_root(
                vec!["pyproject.toml", "ty.toml", "setup.py", "setup.cfg", "requirements.txt", "Pipfile", "pyrightconfig.json"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    if !Flag::opencode_experimental_lsp_ty() {
                        return None;
                    }
                    let ty = which_with_path("ty", None)?;
                    let process = spawn_process(
                        ty.to_str()?,
                        &["server"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Pyright (Python) LSP server
    pub fn pyright() -> Info {
        Info {
            id: "pyright",
            extensions: vec![".py", ".pyi"],
            global: false,
            root: nearest_root(
                vec!["pyproject.toml", "setup.py", "setup.cfg", "requirements.txt", "Pipfile", "pyrightconfig.json"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let pyright = which_with_path("pyright-langserver", None)?;
                    let process = spawn_process(
                        pyright.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Elixir LS server
    pub fn elixir_ls() -> Info {
        Info {
            id: "elixir-ls",
            extensions: vec![".ex", ".exs"],
            global: false,
            root: nearest_root(vec!["mix.exs", "mix.lock"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let elixir_ls = which_with_path("elixir-ls", None)?;
                    let process = spawn_process(
                        elixir_ls.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Zig (ZLS) LSP server
    pub fn zls() -> Info {
        Info {
            id: "zls",
            extensions: vec![".zig", ".zon"],
            global: false,
            root: nearest_root(vec!["build.zig"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let zls = which_with_path("zls", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        zls.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// C# (csharp-ls) LSP server
    pub fn csharp() -> Info {
        Info {
            id: "csharp",
            extensions: vec![".cs"],
            global: false,
            root: nearest_root(vec![".sln", ".csproj", "global.json"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let csharp_ls = which_with_path("csharp-ls", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        csharp_ls.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// F# (fsautocomplete) LSP server
    pub fn fsharp() -> Info {
        Info {
            id: "fsharp",
            extensions: vec![".fs", ".fsi", ".fsx", ".fsscript"],
            global: false,
            root: nearest_root(vec![".sln", ".fsproj", "global.json"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let fsauto = which_with_path("fsautocomplete", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        fsauto.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Swift (SourceKit-LSP) server
    pub fn sourcekit() -> Info {
        Info {
            id: "sourcekit-lsp",
            extensions: vec![".swift", ".objc", ".objcpp"],
            global: false,
            root: nearest_root(vec!["Package.swift"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let sourcekit = which_with_path("sourcekit-lsp", None)?;
                    let process = spawn_process(
                        sourcekit.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Rust Analyzer LSP server
    pub fn rust_analyzer() -> Info {
        Info {
            id: "rust",
            extensions: vec![".rs"],
            global: false,
            root: Box::new(|file: &str| {
                let file_owned = file.to_string();
                Box::pin(async move {
                    // Find Cargo.toml first
                    let file_path = Path::new(&file_owned);
                    let start_dir = file_path.parent()?.to_string_lossy().to_string();
                    let stop_dir = Instance::directory();
                    let worktree = Instance::worktree();

                    let mut crate_root = None;
                    for pattern in &["Cargo.toml", "Cargo.lock"] {
                        let mut current = start_dir.clone();
                        loop {
                            let candidate = Path::new(&current).join(pattern);
                            if candidate.exists() {
                                crate_root = Some(current.clone());
                                break;
                            }
                            if current == stop_dir || Path::new(&current).parent().is_none() {
                                break;
                            }
                            current = Path::new(&current)
                                .parent()?
                                .to_string_lossy()
                                .to_string();
                        }
                        if crate_root.is_some() {
                            break;
                        }
                    }

                    let crate_root = crate_root?;

                    // Search upward for workspace Cargo.toml
                    let mut current_dir = crate_root.clone();
                    loop {
                        let cargo_toml = Path::new(&current_dir).join("Cargo.toml");
                        if cargo_toml.exists() {
                            if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                                if content.contains("[workspace]") {
                                    return Some(current_dir);
                                }
                            }
                        }

                        let parent = Path::new(&current_dir).parent()?;
                        if parent.to_string_lossy() == current_dir {
                            break;
                        }
                        if !current_dir.starts_with(&worktree) {
                            break;
                        }
                        current_dir = parent.to_string_lossy().to_string();
                    }

                    Some(crate_root)
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let ra = which_with_path("rust-analyzer", None)?;
                    let process = spawn_process(
                        ra.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Clangd (C/C++) LSP server
    pub fn clangd() -> Info {
        Info {
            id: "clangd",
            extensions: vec![".c", ".cpp", ".cc", ".cxx", ".c++", ".h", ".hpp", ".hh", ".hxx", ".h++"],
            global: false,
            root: nearest_root(
                vec!["compile_commands.json", "compile_flags.txt", ".clangd", "CMakeLists.txt", "Makefile"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let clangd = which_with_path("clangd", None)?;
                    let process = spawn_process(
                        clangd.to_str()?,
                        &["--background-index", "--clang-tidy"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Svelte LSP server
    pub fn svelte() -> Info {
        Info {
            id: "svelte",
            extensions: vec![".svelte"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let svelte = which_with_path("svelteserver", None)?;
                    let process = spawn_process(
                        svelte.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: Some(HashMap::new()),
                    })
                })
            }),
        }
    }

    /// Astro LSP server
    pub fn astro() -> Info {
        Info {
            id: "astro",
            extensions: vec![".astro"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let astro = which_with_path("astro-ls", None)?;
                    let process = spawn_process(
                        astro.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Java (JDTLS) LSP server
    pub fn jdtls() -> Info {
        Info {
            id: "jdtls",
            extensions: vec![".java"],
            global: false,
            root: nearest_root(
                vec!["pom.xml", "build.gradle", "build.gradle.kts", ".project", ".classpath"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let java = which_with_path("java", None)?;
                    // JDTLS requires complex setup - placeholder
                    LOG.info("JDTLS requires Java 21 or newer", serde_json::json!({}));
                    None
                })
            }),
        }
    }

    /// YAML LSP server
    pub fn yaml_ls() -> Info {
        Info {
            id: "yaml-ls",
            extensions: vec![".yaml", ".yml"],
            global: false,
            root: nearest_root(
                vec!["package-lock.json", "bun.lockb", "bun.lock", "pnpm-lock.yaml", "yarn.lock"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let yaml_ls = which_with_path("yaml-language-server", None)?;
                    let process = spawn_process(
                        yaml_ls.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Lua LSP server
    pub fn lua_ls() -> Info {
        Info {
            id: "lua-ls",
            extensions: vec![".lua"],
            global: false,
            root: nearest_root(
                vec![".luarc.json", ".luarc.jsonc", ".luacheckrc", ".stylua.toml", "stylua.toml", "selene.toml", "selene.yml"],
                None,
            ),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let lua_ls = which_with_path("lua-language-server", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        lua_ls.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// PHP (Intelephense) LSP server
    pub fn php_intelephense() -> Info {
        Info {
            id: "php intelephense",
            extensions: vec![".php"],
            global: false,
            root: nearest_root(vec!["composer.json", "composer.lock", ".php-version"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let intelephense = which_with_path("intelephense", None)?;
                    let process = spawn_process(
                        intelephense.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: Some(HashMap::new()),
                    })
                })
            }),
        }
    }

    /// Dart LSP server
    pub fn dart() -> Info {
        Info {
            id: "dart",
            extensions: vec![".dart"],
            global: false,
            root: nearest_root(vec!["pubspec.yaml", "analysis_options.yaml"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let dart = which_with_path("dart", None)?;
                    let process = spawn_process(
                        dart.to_str()?,
                        &["language-server", "--lsp"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// OCaml LSP server
    pub fn ocaml() -> Info {
        Info {
            id: "ocaml-lsp",
            extensions: vec![".ml", ".mli"],
            global: false,
            root: nearest_root(vec!["dune-project", "dune-workspace", ".merlin", "opam"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let ocamllsp = which_with_path("ocamllsp", None)?;
                    let process = spawn_process(
                        ocamllsp.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Bash LSP server
    pub fn bash_ls() -> Info {
        Info {
            id: "bash",
            extensions: vec![".sh", ".bash", ".zsh", ".ksh"],
            global: false,
            root: Box::new(|_file: &str| {
                Box::pin(async move {
                    Some(Instance::directory())
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bash_ls = which_with_path("bash-language-server", None)?;
                    let process = spawn_process(
                        bash_ls.to_str()?,
                        &["start"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Terraform LSP server
    pub fn terraform_ls() -> Info {
        Info {
            id: "terraform",
            extensions: vec![".tf", ".tfvars"],
            global: false,
            root: nearest_root(vec![".terraform.lock.hcl", "terraform.tfstate"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let tf_ls = which_with_path("terraform-ls", Some(&bin_path.to_string_lossy()))?;
                    let mut init = HashMap::new();
                    init.insert("experimentalFeatures".to_string(), serde_json::json!({
                        "prefillRequiredFields": true,
                        "validateOnSave": true,
                    }));
                    let process = spawn_process(
                        tf_ls.to_str()?,
                        &["serve"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: Some(init),
                    })
                })
            }),
        }
    }

    /// TexLab (LaTeX) LSP server
    pub fn texlab() -> Info {
        Info {
            id: "texlab",
            extensions: vec![".tex", ".bib"],
            global: false,
            root: nearest_root(vec![".latexmkrc", "latexmkrc", ".texlabroot", "texlabroot"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let texlab = which_with_path("texlab", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        texlab.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Dockerfile LSP server
    pub fn dockerfile_ls() -> Info {
        Info {
            id: "dockerfile",
            extensions: vec![".dockerfile", "Dockerfile"],
            global: false,
            root: Box::new(|_file: &str| {
                Box::pin(async move {
                    Some(Instance::directory())
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let docker_ls = which_with_path("docker-langserver", None)?;
                    let process = spawn_process(
                        docker_ls.to_str()?,
                        &["--stdio"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Gleam LSP server
    pub fn gleam() -> Info {
        Info {
            id: "gleam",
            extensions: vec![".gleam"],
            global: false,
            root: nearest_root(vec!["gleam.toml"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let gleam = which_with_path("gleam", None)?;
                    let process = spawn_process(
                        gleam.to_str()?,
                        &["lsp"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Clojure LSP server
    pub fn clojure() -> Info {
        Info {
            id: "clojure-lsp",
            extensions: vec![".clj", ".cljs", ".cljc", ".edn"],
            global: false,
            root: nearest_root(vec!["deps.edn", "project.clj", "shadow-cljs.edn", "bb.edn", "build.boot"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let clj_lsp = which_with_path("clojure-lsp", None)?;
                    let process = spawn_process(
                        clj_lsp.to_str()?,
                        &["listen"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Nixd (Nix) LSP server
    pub fn nixd() -> Info {
        Info {
            id: "nixd",
            extensions: vec![".nix"],
            global: false,
            root: Box::new(|file: &str| {
                let file_owned = file.to_string();
                Box::pin(async move {
                    // First look for flake.nix
                    let file_path = Path::new(&file_owned);
                    let start_dir = file_path.parent()?.to_string_lossy().to_string();
                    let stop_dir = Instance::directory();
                    let worktree = Instance::worktree();

                    let mut current = start_dir.clone();
                    loop {
                        let candidate = Path::new(&current).join("flake.nix");
                        if candidate.exists() && current != stop_dir {
                            return Some(current);
                        }
                        if current == stop_dir || Path::new(&current).parent().is_none() {
                            break;
                        }
                        current = Path::new(&current)
                            .parent()?
                            .to_string_lossy()
                            .to_string();
                    }

                    // Fall back to git root or instance directory
                    if !worktree.is_empty() && worktree != stop_dir {
                        return Some(worktree);
                    }
                    Some(stop_dir)
                })
            }),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let nixd = which_with_path("nixd", None)?;
                    let process = spawn_process(
                        nixd.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Tinymist (Typst) LSP server
    pub fn tinymist() -> Info {
        Info {
            id: "tinymist",
            extensions: vec![".typ", ".typc"],
            global: false,
            root: nearest_root(vec!["typst.toml"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let bin_path = Global::path_bin();
                    let tinymist = which_with_path("tinymist", Some(&bin_path.to_string_lossy()))?;
                    let process = spawn_process(
                        tinymist.to_str()?,
                        &[],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Haskell Language Server
    pub fn hls() -> Info {
        Info {
            id: "haskell-language-server",
            extensions: vec![".hs", ".lhs"],
            global: false,
            root: nearest_root(vec!["stack.yaml", "cabal.project", "hie.yaml"], None),
            spawn: Box::new(|root: &str| {
                let root_owned = root.to_string();
                Box::pin(async move {
                    let hls = which_with_path("haskell-language-server-wrapper", None)?;
                    let process = spawn_process(
                        hls.to_str()?,
                        &["--lsp"],
                        &root_owned,
                        None,
                    ).ok()?;
                    Some(Handle {
                        process,
                        initialization: None,
                    })
                })
            }),
        }
    }

    /// Get all registered LSP servers
    pub fn all_servers() -> Vec<Info> {
        vec![
            deno(),
            typescript(),
            vue(),
            eslint(),
            oxlint(),
            biome(),
            gopls(),
            rubocop(),
            ty(),
            pyright(),
            elixir_ls(),
            zls(),
            csharp(),
            fsharp(),
            sourcekit(),
            rust_analyzer(),
            clangd(),
            svelte(),
            astro(),
            jdtls(),
            yaml_ls(),
            lua_ls(),
            php_intelephense(),
            dart(),
            ocaml(),
            bash_ls(),
            terraform_ls(),
            texlab(),
            dockerfile_ls(),
            gleam(),
            clojure(),
            nixd(),
            tinymist(),
            hls(),
        ]
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_all_servers_defined() {
            let servers = all_servers();
            assert!(!servers.is_empty());
            // Check some common servers exist
            let ids: Vec<&str> = servers.iter().map(|s| s.id).collect();
            assert!(ids.contains(&"typescript"));
            assert!(ids.contains(&"rust"));
            assert!(ids.contains(&"gopls"));
        }

        #[test]
        fn test_rust_analyzer_extensions() {
            let ra = rust_analyzer();
            assert!(ra.extensions.contains(&".rs"));
        }

        #[test]
        fn test_typescript_extensions() {
            let ts = typescript();
            assert!(ts.extensions.contains(&".ts"));
            assert!(ts.extensions.contains(&".tsx"));
            assert!(ts.extensions.contains(&".js"));
        }
    }
}

// Re-export at module level
pub use lsp_server::*;
