use std::path::{Path, PathBuf};

pub mod filesystem {
    use super::*;

    /// On Windows, normalize a path to its canonical casing using the filesystem.
    /// This is needed because Windows paths are case-insensitive but LSP servers
    /// may return paths with different casing than what we send them.
    pub fn normalize_path(p: &str) -> String {
        if cfg!(target_os = "windows") {
            if let Ok(canonical) = std::fs::canonicalize(p) {
                return canonical.to_string_lossy().to_string();
            }
        }
        p.to_string()
    }

    pub fn overlaps(a: &str, b: &str) -> bool {
        let rel_a = pathdiff::diff_paths(a, b);
        let rel_b = pathdiff::diff_paths(b, a);

        let rel_a_str = rel_a.as_ref().map(|p| p.to_string_lossy()).unwrap_or_default();
        let rel_b_str = rel_b.as_ref().map(|p| p.to_string_lossy()).unwrap_or_default();

        rel_a_str.is_empty() || !rel_a_str.starts_with("..") ||
        rel_b_str.is_empty() || !rel_b_str.starts_with("..")
    }

    pub fn contains(parent: &str, child: &str) -> bool {
        let rel = pathdiff::diff_paths(child, parent);
        !rel.as_ref()
            .map(|p| p.to_string_lossy().starts_with(".."))
            .unwrap_or(true)
    }

    pub async fn find_up(target: &str, start: &str, stop: Option<&str>) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let mut current = PathBuf::from(start);
        let mut result = Vec::new();

        loop {
            let search = current.join(target);
            if search.exists() {
                result.push(search.to_string_lossy().to_string());
            }

            if stop.map_or(false, |s| current == Path::new(s)) {
                break;
            }

            let parent = current.parent();
            if parent.is_none() || parent == Some(&current) {
                break;
            }
            current = parent.unwrap().to_path_buf();
        }

        Ok(result)
    }

    pub fn up(targets: &[String], start: &str, stop: Option<&str>) -> impl Iterator<Item = String> {
        let mut current = PathBuf::from(start);
        let mut results = Vec::new();

        loop {
            for target in targets {
                let search = current.join(target);
                if search.exists() {
                    results.push(search.to_string_lossy().to_string());
                }
            }

            if stop.map_or(false, |s| current == Path::new(s)) {
                break;
            }

            let parent = current.parent();
            if parent.is_none() || parent == Some(&current) {
                break;
            }
            current = parent.unwrap().to_path_buf();
        }

        results.into_iter()
    }
      if (stop === current) break
      const parent = dirname(current)
      if (parent === current) break
      current = parent
    }
  }

  export async function globUp(pattern: string, start: string, stop?: string) {
    let current = start
    const result = []
    while (true) {
      try {
        const glob = new Bun.Glob(pattern)
        for await (const match of glob.scan({
          cwd: current,
          absolute: true,
          onlyFiles: true,
          followSymlinks: true,
          dot: true,
        })) {
          result.push(match)
        }
      } catch {
        // Skip invalid glob patterns
      }
      if (stop === current) break
      const parent = dirname(current)
      if (parent === current) break
      current = parent
    }
    return result
  }
}
