use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;
use tokio::io::{AsyncRead, AsyncWrite};
use serde::{Deserialize, Serialize};

pub type ShellFunction = fn(Vec<u8>) -> Vec<u8>;

#[derive(Debug, Clone)]
pub enum ShellExpression {
    String(String),
    Raw(String),
    Array(Vec<ShellExpression>),
    Stream(Box<dyn AsyncRead + Send + Unpin>),
}

impl std::fmt::Display for ShellExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShellExpression::String(s) => write!(f, "{}", s),
            ShellExpression::Raw(s) => write!(f, "{}", s),
            ShellExpression::Array(arr) => {
                for expr in arr {
                    write!(f, "{}", expr)?;
                }
                Ok(())
            }
            ShellExpression::Stream(_) => write!(f, "[stream]"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Shell {
    env: HashMap<String, String>,
    cwd: Option<PathBuf>,
    throws: bool,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            env: std::env::vars().collect(),
            cwd: None,
            throws: true,
        }
    }

    pub fn braces(&self, pattern: &str) -> Vec<String> {
        // Simple brace expansion implementation
        // This is a simplified version - real implementation would be more complex
        vec![pattern.to_string()]
    }

    pub fn escape(&self, input: &str) -> String {
        // Basic shell escaping
        input.replace("'", "\\'").replace("\"", "\\\"")
    }

    pub fn env(mut self, new_env: Option<HashMap<String, Option<String>>>) -> Self {
        if let Some(env) = new_env {
            for (key, value) in env {
                if let Some(val) = value {
                    self.env.insert(key, val);
                } else {
                    self.env.remove(&key);
                }
            }
        }
        self
    }

    pub fn cwd(mut self, new_cwd: Option<String>) -> Self {
        self.cwd = new_cwd.map(PathBuf::from);
        self
    }

    pub fn nothrow(mut self) -> Self {
        self.throws = false;
        self
    }

    pub fn throws(mut self, should_throw: bool) -> Self {
        self.throws = should_throw;
        self
    }

    pub async fn execute(&self, command: &str) -> Result<ShellOutput, Box<dyn std::error::Error + Send + Sync>> {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(command);

        cmd.envs(&self.env);
        if let Some(cwd) = &self.cwd {
            cmd.current_dir(cwd);
        }

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let output = cmd.output().await?;

        let shell_output = ShellOutput {
            stdout: output.stdout,
            stderr: output.stderr,
            exit_code: output.status.code().unwrap_or(-1),
        };

        if self.throws && !output.status.success() {
            return Err(Box::new(ShellError(shell_output)));
        }

        Ok(shell_output)
    }
}

#[derive(Debug, Clone)]
pub struct ShellOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit_code: i32,
}

impl ShellOutput {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.stdout).to_string()
    }

    pub fn json<T: for<'de> Deserialize<'de>>(&self) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
        Ok(serde_json::from_slice(&self.stdout)?)
    }

    pub fn array_buffer(&self) -> Vec<u8> {
        self.stdout.clone()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.stdout
    }
}

#[derive(Debug)]
pub struct ShellError(ShellOutput);

impl std::fmt::Display for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Shell command failed with exit code {}", self.0.exit_code)
    }
}

impl std::error::Error for ShellError {}
