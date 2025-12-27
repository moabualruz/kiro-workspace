use std::process::{Command, Child};
use std::path::Path;
use tokio::time::{sleep, Duration};
use crate::flag::flag;

const SIGKILL_TIMEOUT_MS: u64 = 200;

pub mod shell {
    use super::*;

    pub async fn kill_tree(proc: &mut Child, exited: Option<Box<dyn Fn() -> bool + Send + Sync>>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let pid = proc.id();
        if pid == 0 || exited.as_ref().map_or(false, |f| f()) {
            return Ok(());
        }

        if cfg!(target_os = "windows") {
            let _ = Command::new("taskkill")
                .args(&["/pid", &pid.to_string(), "/f", "/t"])
                .stdout(std::process::Stdio::null())
                .spawn();
            return Ok(());
        }

        // Unix-like systems
        unsafe {
            // Send SIGTERM to process group
            libc::kill(-(pid as i32), libc::SIGTERM);
        }

        sleep(Duration::from_millis(SIGKILL_TIMEOUT_MS)).await;

        if !exited.as_ref().map_or(false, |f| f()) {
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }
        }

        Ok(())
    }

    lazy_static::lazy_static! {
        static ref BLACKLIST: std::collections::HashSet<&'static str> = {
            let mut set = std::collections::HashSet::new();
            set.insert("fish");
            set.insert("nu");
            set
        };
    }

    fn fallback() -> String {
        if cfg!(target_os = "windows") {
            if let Some(git_bash_path) = flag::opencode_git_bash_path() {
                return git_bash_path;
            }

            if let Ok(git_path) = which::which("git") {
                let bash_path = git_path.parent().unwrap().parent().unwrap().join("bin").join("bash.exe");
                if bash_path.exists() {
                    return bash_path.to_string_lossy().to_string();
                }
            }

            return std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_string());
        }

        if cfg!(target_os = "macos") {
            return "/bin/zsh".to_string();
        }

        // Try to find bash
        if let Ok(bash_path) = which::which("bash") {
            return bash_path.to_string_lossy().to_string();
        }

        "/bin/sh".to_string()
    }

    lazy_static::lazy_static! {
        static ref PREFERRED: String = {
            std::env::var("SHELL").unwrap_or_else(|_| fallback())
        };

        static ref ACCEPTABLE: String = {
            if let Ok(shell) = std::env::var("SHELL") {
                let basename = Path::new(&shell).file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");

                if !BLACKLIST.contains(basename) {
                    shell
                } else {
                    fallback()
                }
            } else {
                fallback()
            }
        };
    }

    pub fn preferred() -> &'static str {
        &PREFERRED
    }

    pub fn acceptable() -> &'static str {
        &ACCEPTABLE
    }
    const bash = Bun.which("bash")
    if (bash) return bash
    return "/bin/sh"
  }

  export const preferred = lazy(() => {
    const s = process.env.SHELL
    if (s) return s
    return fallback()
  })

  export const acceptable = lazy(() => {
    const s = process.env.SHELL
    if (s && !BLACKLIST.has(process.platform === "win32" ? path.win32.basename(s) : path.basename(s))) return s
    return fallback()
  })
}
