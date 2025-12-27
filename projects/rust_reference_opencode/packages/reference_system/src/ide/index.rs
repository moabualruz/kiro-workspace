use serde::{Deserialize, Serialize};
use std::process::Command;
use crate::bus::bus_event;
use crate::bus::Bus;
use crate::util::log::Log;

#[derive(Debug, Clone)]
struct SupportedIde {
    name: &'static str,
    cmd: &'static str,
}

const SUPPORTED_IDES: &[SupportedIde] = &[
    SupportedIde { name: "Windsurf", cmd: "windsurf" },
    SupportedIde { name: "Visual Studio Code - Insiders", cmd: "code-insiders" },
    SupportedIde { name: "Visual Studio Code", cmd: "code" },
    SupportedIde { name: "Cursor", cmd: "cursor" },
    SupportedIde { name: "VSCodium", cmd: "codium" },
];

pub mod ide {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("ide");
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct InstallFailedError {
        pub stderr: String,
    }

    impl std::fmt::Display for InstallFailedError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Install failed: {}", self.stderr)
        }
    }

    impl std::error::Error for InstallFailedError {}

    pub fn ide() -> &'static str {
        if std::env::var("TERM_PROGRAM").as_deref() == Ok("vscode") {
            if let Ok(git_askpass) = std::env::var("GIT_ASKPASS") {
                for ide in SUPPORTED_IDES {
                    if git_askpass.contains(ide.name) {
                        return ide.name;
                    }
                }
            }
        }
        "unknown"
    }

    pub fn already_installed() -> bool {
        matches!(std::env::var("OPENCODE_CALLER").as_deref(),
            Ok("vscode") | Ok("vscode-insiders"))
    }

    pub async fn install(ide_name: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let cmd = SUPPORTED_IDES.iter()
            .find(|ide| ide.name == ide_name)
            .map(|ide| ide.cmd)
            .ok_or_else(|| format!("Unknown IDE: {}", ide_name))?;

        let output = Command::new(cmd)
            .args(&["--install-extension", "sst-dev.opencode"])
            .output()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        LOG.info("installed", serde_json::json!({
            "ide": ide_name,
            "stdout": stdout,
            "stderr": stderr
        }));

        if !output.status.success() {
            return Err(InstallFailedError {
                stderr: stderr.to_string(),
            }.into());
        }

        if stdout.contains("already installed") {
            return Err("Already installed".into());
        }

        Ok(())
    }

  export async function install(ide: (typeof SUPPORTED_IDES)[number]["name"]) {
    const cmd = SUPPORTED_IDES.find((i) => i.name === ide)?.cmd
    if (!cmd) throw new Error(`Unknown IDE: ${ide}`)

    const p = spawn([cmd, "--install-extension", "sst-dev.opencode"], {
      stdout: "pipe",
      stderr: "pipe",
    })
    await p.exited
    const stdout = await new Response(p.stdout).text()
    const stderr = await new Response(p.stderr).text()

    log.info("installed", {
      ide,
      stdout,
      stderr,
    })

    if (p.exitCode !== 0) {
      throw new InstallFailedError({ stderr })
    }
    if (stdout.includes("already installed")) {
      throw new AlreadyInstalledError({})
    }
  }
}
