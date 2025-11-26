use anyhow::{Context, Result};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Get the workspace root directory
pub fn get_workspace_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;

    // Look for .kiro directory
    loop {
        if current.join(".kiro").exists() {
            return Ok(current);
        }

        if !current.pop() {
            break;
        }
    }

    // Fallback to current directory
    Ok(std::env::current_dir()?)
}

/// Copy directory recursively
pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if ty.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}

/// Replace placeholders in a file
pub fn replace_placeholders_in_file(
    path: &Path,
    placeholders: &HashMap<String, String>,
) -> Result<()> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let mut modified = content;
    let mut changed = false;

    for (placeholder, value) in placeholders {
        let re = Regex::new(&regex::escape(placeholder))?;
        if re.is_match(&modified) {
            modified = re.replace_all(&modified, value).to_string();
            changed = true;
        }
    }

    if changed {
        fs::write(path, modified)
            .with_context(|| format!("Failed to write file: {}", path.display()))?;
    }

    Ok(())
}

/// Replace placeholders in all files in a directory
pub fn replace_placeholders_in_dir(
    dir: &Path,
    placeholders: &HashMap<String, String>,
) -> Result<usize> {
    let extensions = [
        "md", "json", "yaml", "yml", "toml", "ts", "js", "py", "rs", "go", "kt", "java", "php",
        "dart", "txt", "sh", "ps1", "gradle", "xml", "html", "css", "scss",
    ];

    let mut count = 0;

    for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension() {
                if let Some(ext_str) = ext.to_str() {
                    if extensions.contains(&ext_str)
                        && replace_placeholders_in_file(path, placeholders).is_ok()
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    Ok(count)
}

/// Generate name variations for templates
pub fn generate_name_variations(name: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();

    // Original
    map.insert("{{Name}}".to_string(), name.to_string());

    // Lowercase
    map.insert("{{name}}".to_string(), name.to_lowercase());

    // Uppercase
    map.insert("{{NAME}}".to_string(), name.to_uppercase());

    // Kebab case
    let kebab = to_kebab_case(name);
    map.insert("{{name-kebab}}".to_string(), kebab);

    // Snake case
    let snake = to_snake_case(name);
    map.insert("{{name_snake}}".to_string(), snake);

    // Pascal case (same as original if already PascalCase)
    map.insert("{{NamePascal}}".to_string(), name.to_string());

    // Camel case
    let camel = to_camel_case(name);
    map.insert("{{nameCamel}}".to_string(), camel);

    map
}

fn to_kebab_case(s: &str) -> String {
    // This regex is a compile-time constant pattern, safe to unwrap
    let re = Regex::new(r"([A-Z])").expect("valid regex pattern");
    re.replace_all(s, "-$1")
        .to_lowercase()
        .trim_start_matches('-')
        .to_string()
}

fn to_snake_case(s: &str) -> String {
    // This regex is a compile-time constant pattern, safe to unwrap
    let re = Regex::new(r"([A-Z])").expect("valid regex pattern");
    re.replace_all(s, "_$1")
        .to_lowercase()
        .trim_start_matches('_')
        .to_string()
}

fn to_camel_case(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }

    let mut chars = s.chars();
    let first = chars
        .next()
        .expect("string is not empty")
        .to_lowercase()
        .to_string();
    first + chars.as_str()
}
