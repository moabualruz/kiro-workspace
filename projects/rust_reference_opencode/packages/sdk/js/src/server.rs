use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::{Command, Child};
use tokio::time::timeout;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;
use regex::Regex;

#[derive(Debug, Clone)]
pub struct ServerOptions {
    pub hostname: String,
    pub port: u16,
    pub signal: Option<CancellationToken>,
    pub timeout: Duration,
    pub config: Option<serde_json::Value>,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            hostname: "127.0.0.1".to_string(),
            port: 4096,
            signal: None,
            timeout: Duration::from_millis(5000),
            config: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TuiOptions {
    pub project: Option<String>,
    pub model: Option<String>,
    pub session: Option<String>,
    pub agent: Option<String>,
    pub signal: Option<CancellationToken>,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug)]
pub struct Server {
    url: String,
    process: Child,
}

impl Server {
    pub fn url(&self) -> &str {
        &self.url
    }

    pub async fn close(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.process.kill().await?;
        Ok(())
    }
}

pub async fn create_opencode_server(options: ServerOptions) -> Result<Server, Box<dyn std::error::Error + Send + Sync>> {
    let mut cmd = Command::new("opencode");
    cmd.args([
        "serve",
        &format!("--hostname={}", options.hostname),
        &format!("--port={}", options.port),
    ]);

    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut env = std::env::vars().collect::<HashMap<String, String>>();
    env.insert(
        "OPENCODE_CONFIG_CONTENT".to_string(),
        serde_json::to_string(&options.config.unwrap_or_default())?,
    );
    cmd.envs(env);

    let mut child = cmd.spawn()?;

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout).lines();

    let url_regex = Regex::new(r"on\s+(https?://[^\s]+)")?;

    let url_future = async {
        let mut output = String::new();
        while let Ok(Some(line)) = reader.next_line().await {
            output.push_str(&line);
            output.push('\n');

            if line.starts_with("opencode server listening") {
                if let Some(captures) = url_regex.captures(&line) {
                    if let Some(url_match) = captures.get(1) {
                        return Ok(url_match.as_str().to_string());
                    }
                }
                return Err(format!("Failed to parse server URL from output: {}", line).into());
            }
        }
        Err("Server did not start listening within timeout".into())
    };

    let url = timeout(options.timeout, url_future).await??;

    Ok(Server {
        url,
        process: child,
    })
}

#[derive(Debug)]
pub struct Tui {
    process: Child,
}

impl Tui {
    pub async fn close(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.process.kill().await?;
        Ok(())
    }
}

pub fn create_opencode_tui(options: TuiOptions) -> Result<Tui, Box<dyn std::error::Error + Send + Sync>> {
    let mut args = vec!["tui".to_string()];

    if let Some(project) = options.project {
        args.push(format!("--project={}", project));
    }
    if let Some(model) = options.model {
        args.push(format!("--model={}", model));
    }
    if let Some(session) = options.session {
        args.push(format!("--session={}", session));
    }
    if let Some(agent) = options.agent {
        args.push(format!("--agent={}", agent));
    }

    let mut cmd = Command::new("opencode");
    cmd.args(args);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());

    let mut env = std::env::vars().collect::<HashMap<String, String>>();
    env.insert(
        "OPENCODE_CONFIG_CONTENT".to_string(),
        serde_json::to_string(&options.config.unwrap_or_default())?,
    );
    cmd.envs(env);

    let child = cmd.spawn()?;

    Ok(Tui { process: child })
}
