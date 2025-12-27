use clap::{Arg, Command, ArgMatches, ArgAction};
use std::io::{self, Read};
use std::path::Path;
use tokio::fs;
use crate::cli::cmd::cmd;
use crate::cli::ui::UI;
use crate::flag::flag::Flag;
use crate::cli::bootstrap::bootstrap;
use crate::command::Command as OpencodeCommand;
use crate::sdk::v2::client::{create_opencode_client, OpencodeClient};
use crate::server::server::Server;
use crate::provider::provider::Provider;
use crate::agent::agent::Agent;

lazy_static::lazy_static! {
    static ref TOOL_COLORS: std::collections::HashMap<&'static str, (&'static str, &'static str)> = {
        let mut m = std::collections::HashMap::new();
        m.insert("todowrite", ("Todo", UI::Style::TEXT_WARNING_BOLD));
        m.insert("todoread", ("Todo", UI::Style::TEXT_WARNING_BOLD));
        m.insert("bash", ("Bash", UI::Style::TEXT_DANGER_BOLD));
        m.insert("edit", ("Edit", UI::Style::TEXT_SUCCESS_BOLD));
        m.insert("glob", ("Glob", UI::Style::TEXT_INFO_BOLD));
        m.insert("grep", ("Grep", UI::Style::TEXT_INFO_BOLD));
        m.insert("list", ("List", UI::Style::TEXT_INFO_BOLD));
        m.insert("read", ("Read", UI::Style::TEXT_HIGHLIGHT_BOLD));
        m.insert("write", ("Write", UI::Style::TEXT_SUCCESS_BOLD));
        m.insert("websearch", ("Search", UI::Style::TEXT_DIM_BOLD));
        m
    };
}

pub struct RunCommand;

impl crate::cli::cmd::CommandModule<(), RunArgs> for RunCommand {
    fn command(&self) -> Command {
        Command::new("run")
            .about("run opencode with a message")
            .arg(
                Arg::new("message")
                    .help("message to send")
                    .action(ArgAction::Set)
                    .num_args(0..)
            )
            .arg(
                Arg::new("command")
                    .long("command")
                    .help("the command to run, use message for args")
            )
            .arg(
                Arg::new("continue")
                    .short('c')
                    .long("continue")
                    .help("continue the last session")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("session")
                    .short('s')
                    .long("session")
                    .help("session id to continue")
            )
            .arg(
                Arg::new("share")
                    .long("share")
                    .help("share the session")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("model")
                    .short('m')
                    .long("model")
                    .help("model to use in the format of provider/model")
            )
            .arg(
                Arg::new("agent")
                    .long("agent")
                    .help("agent to use")
            )
            .arg(
                Arg::new("format")
                    .long("format")
                    .help("format: default (formatted) or json (raw JSON events)")
                    .value_parser(["default", "json"])
                    .default_value("default")
            )
            .arg(
                Arg::new("file")
                    .short('f')
                    .long("file")
                    .help("file(s) to attach to message")
                    .action(ArgAction::Append)
            )
            .arg(
                Arg::new("title")
                    .long("title")
                    .help("title for the session (uses truncated prompt if no value provided)")
            )
            .arg(
                Arg::new("attach")
                    .long("attach")
                    .help("attach to a running opencode server (e.g., http://localhost:4096)")
            )
            .arg(
                Arg::new("port")
                    .long("port")
                    .help("port for the local server (defaults to random port if no value provided)")
                    .value_parser(clap::value_parser!(u16))
            )
    }

    fn handler(&self, args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let rt = tokio::runtime::Runtime::new()?;

        rt.block_on(async {
            // Build message from args
            let mut message_parts = Vec::new();
            if let Some(messages) = args.get_many::<String>("message") {
                for msg in messages {
                    if msg.contains(' ') {
                        message_parts.push(format!("\"{}\"", msg.replace("\"", "\\\"")));
                    } else {
                        message_parts.push(msg.clone());
                    }
                }
            }
            let mut message = message_parts.join(" ");

            // Handle stdin if not TTY
            if !atty::is(atty::Stream::Stdin) {
                let mut stdin_content = String::new();
                io::stdin().read_to_string(&mut stdin_content)?;
                if !stdin_content.is_empty() {
                    message.push_str("\n");
                    message.push_str(&stdin_content);
                }
            }

            // Process file attachments
            let mut file_parts = Vec::new();
            if let Some(files) = args.get_many::<String>("file") {
                for file_path in files {
                    let resolved_path = Path::new(file_path);
                    let resolved_path = if resolved_path.is_absolute() {
                        resolved_path.to_path_buf()
                    } else {
                        std::env::current_dir()?.join(resolved_path)
                    };

                    if !resolved_path.exists() {
                        UI::error(&format!("File not found: {}", file_path));
                        std::process::exit(1);
                    }

                    let metadata = fs::metadata(&resolved_path).await?;
                    let mime = if metadata.is_dir() {
                        "application/x-directory"
                    } else {
                        "text/plain"
                    };

                    file_parts.push(FilePart {
                        file_type: "file".to_string(),
                        url: format!("file://{}", resolved_path.display()),
                        filename: resolved_path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                        mime: mime.to_string(),
                    });
                }
            }

            if message.trim().is_empty() && args.get_one::<String>("command").is_none() {
                UI::error("You must provide a message or a command");
                std::process::exit(1);
            }

            // Main execution logic
            let execute = |sdk: &OpencodeClient, session_id: &str| async {
                // Event processing logic would go here
                // Simplified for translation
                println!("Executing with session: {}", session_id);
                Ok(())
            };

            // Handle attach mode
            if let Some(attach_url) = args.get_one::<String>("attach") {
                let sdk = create_opencode_client(attach_url.clone());

                let session_id = self.resolve_session_id(&sdk, args).await?;

                // Share session if requested
                if args.get_flag("share") || Flag::opencode_auto_share() {
                    // Sharing logic would go here
                    println!("Session sharing logic would be implemented here");
                }

                return execute(&sdk, &session_id).await;
            }

            // Local server mode
            let port = args.get_one::<u16>("port").copied().unwrap_or(0);
            bootstrap(&std::env::current_dir()?.to_string_lossy(), || async {
                let server = Server::listen(port, "127.0.0.1").await?;
                let base_url = format!("http://127.0.0.1:{}", server.port());
                let sdk = create_opencode_client(base_url);

                // Validate command if specified
                if let Some(cmd_name) = args.get_one::<String>("command") {
                    if !OpencodeCommand::exists(cmd_name).await? {
                        server.stop().await?;
                        UI::error(&format!("Command \"{}\" not found", cmd_name));
                        std::process::exit(1);
                    }
                }

                let session_id = self.resolve_session_id(&sdk, args).await?;

                // Share session if requested
                if args.get_flag("share") || Flag::opencode_auto_share() {
                    // Sharing logic would go here
                    println!("Session sharing logic would be implemented here");
                }

                execute(&sdk, &session_id).await?;
                server.stop().await?;

                Ok(())
            }).await
        })
    }
}

impl RunCommand {
    async fn resolve_session_id(&self, sdk: &OpencodeClient, args: &ArgMatches) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if args.get_flag("continue") {
            // Get most recent session
            let sessions = sdk.session_list().await?;
            if let Some(session) = sessions.into_iter().find(|s| s.parent_id.is_none()) {
                return Ok(session.id);
            }
        }

        if let Some(session_id) = args.get_one::<String>("session") {
            return Ok(session_id.clone());
        }

        // Create new session
        let title = args.get_one::<String>("title").cloned();
        let session = sdk.session_create(title).await?;
        Ok(session.id)
    }
}

#[derive(Debug, Clone)]
pub struct RunArgs {
    pub message: Vec<String>,
    pub command: Option<String>,
    pub continue_session: bool,
    pub session: Option<String>,
    pub share: bool,
    pub model: Option<String>,
    pub agent: Option<String>,
    pub format: String,
    pub files: Vec<String>,
    pub title: Option<String>,
    pub attach: Option<String>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct FilePart {
    pub file_type: String,
    pub url: String,
    pub filename: String,
    pub mime: String,
}
    let message = [...args.message, ...(args["--"] || [])]
      .map((arg) => (arg.includes(" ") ? `"${arg.replace(/"/g, '\\"')}"` : arg))
      .join(" ")

    const fileParts: any[] = []
    if (args.file) {
      const files = Array.isArray(args.file) ? args.file : [args.file]

      for (const filePath of files) {
        const resolvedPath = path.resolve(process.cwd(), filePath)
        const file = Bun.file(resolvedPath)
        const stats = await file.stat().catch(() => {})
        if (!stats) {
          UI.error(`File not found: ${filePath}`)
          process.exit(1)
        }
        if (!(await file.exists())) {
          UI.error(`File not found: ${filePath}`)
          process.exit(1)
        }

        const stat = await file.stat()
        const mime = stat.isDirectory() ? "application/x-directory" : "text/plain"

        fileParts.push({
          type: "file",
          url: `file://${resolvedPath}`,
          filename: path.basename(resolvedPath),
          mime,
        })
      }
    }

    if (!process.stdin.isTTY) message += "\n" + (await Bun.stdin.text())

    if (message.trim().length === 0 && !args.command) {
      UI.error("You must provide a message or a command")
      process.exit(1)
    }

    const execute = async (sdk: OpencodeClient, sessionID: string) => {
      const printEvent = (color: string, type: string, title: string) => {
        UI.println(
          color + `|`,
          UI.Style.TEXT_NORMAL + UI.Style.TEXT_DIM + ` ${type.padEnd(7, " ")}`,
          "",
          UI.Style.TEXT_NORMAL + title,
        )
      }

      const outputJsonEvent = (type: string, data: any) => {
        if (args.format === "json") {
          process.stdout.write(JSON.stringify({ type, timestamp: Date.now(), sessionID, ...data }) + EOL)
          return true
        }
        return false
      }

      const events = await sdk.event.subscribe()
      let errorMsg: string | undefined

      const eventProcessor = (async () => {
        for await (const event of events.stream) {
          if (event.type === "message.part.updated") {
            const part = event.properties.part
            if (part.sessionID !== sessionID) continue

            if (part.type === "tool" && part.state.status === "completed") {
              if (outputJsonEvent("tool_use", { part })) continue
              const [tool, color] = TOOL[part.tool] ?? [part.tool, UI.Style.TEXT_INFO_BOLD]
              const title =
                part.state.title ||
                (Object.keys(part.state.input).length > 0 ? JSON.stringify(part.state.input) : "Unknown")
              printEvent(color, tool, title)
              if (part.tool === "bash" && part.state.output?.trim()) {
                UI.println()
                UI.println(part.state.output)
              }
            }

            if (part.type === "step-start") {
              if (outputJsonEvent("step_start", { part })) continue
            }

            if (part.type === "step-finish") {
              if (outputJsonEvent("step_finish", { part })) continue
            }

            if (part.type === "text" && part.time?.end) {
              if (outputJsonEvent("text", { part })) continue
              const isPiped = !process.stdout.isTTY
              if (!isPiped) UI.println()
              process.stdout.write((isPiped ? part.text : UI.markdown(part.text)) + EOL)
              if (!isPiped) UI.println()
            }
          }

          if (event.type === "session.error") {
            const props = event.properties
            if (props.sessionID !== sessionID || !props.error) continue
            let err = String(props.error.name)
            if ("data" in props.error && props.error.data && "message" in props.error.data) {
              err = String(props.error.data.message)
            }
            errorMsg = errorMsg ? errorMsg + EOL + err : err
            if (outputJsonEvent("error", { error: props.error })) continue
            UI.error(err)
          }

          if (event.type === "session.idle" && event.properties.sessionID === sessionID) {
            break
          }

          if (event.type === "permission.updated") {
            const permission = event.properties
            if (permission.sessionID !== sessionID) continue
            const result = await select({
              message: `Permission required to run: ${permission.title}`,
              options: [
                { value: "once", label: "Allow once" },
                { value: "always", label: "Always allow" },
                { value: "reject", label: "Reject" },
              ],
              initialValue: "once",
            }).catch(() => "reject")
            const response = (result.toString().includes("cancel") ? "reject" : result) as "once" | "always" | "reject"
            await sdk.permission.respond({
              sessionID,
              permissionID: permission.id,
              response,
            })
          }
        }
      })()

      // Validate agent if specified
      const resolvedAgent = await (async () => {
        if (!args.agent) return undefined
        const agent = await Agent.get(args.agent)
        if (!agent) {
          UI.println(
            UI.Style.TEXT_WARNING_BOLD + "!",
            UI.Style.TEXT_NORMAL,
            `agent "${args.agent}" not found. Falling back to default agent`,
          )
          return undefined
        }
        if (agent.mode === "subagent") {
          UI.println(
            UI.Style.TEXT_WARNING_BOLD + "!",
            UI.Style.TEXT_NORMAL,
            `agent "${args.agent}" is a subagent, not a primary agent. Falling back to default agent`,
          )
          return undefined
        }
        return args.agent
      })()

      if (args.command) {
        await sdk.session.command({
          sessionID,
          agent: resolvedAgent,
          model: args.model,
          command: args.command,
          arguments: message,
        })
      } else {
        const modelParam = args.model ? Provider.parseModel(args.model) : undefined
        await sdk.session.prompt({
          sessionID,
          agent: resolvedAgent,
          model: modelParam,
          parts: [...fileParts, { type: "text", text: message }],
        })
      }

      await eventProcessor
      if (errorMsg) process.exit(1)
    }

    if (args.attach) {
      const sdk = createOpencodeClient({ baseUrl: args.attach })

      const sessionID = await (async () => {
        if (args.continue) {
          const result = await sdk.session.list()
          return result.data?.find((s) => !s.parentID)?.id
        }
        if (args.session) return args.session

        const title =
          args.title !== undefined
            ? args.title === ""
              ? message.slice(0, 50) + (message.length > 50 ? "..." : "")
              : args.title
            : undefined

        const result = await sdk.session.create(title ? { title } : {})
        return result.data?.id
      })()

      if (!sessionID) {
        UI.error("Session not found")
        process.exit(1)
      }

      const cfgResult = await sdk.config.get()
      if (cfgResult.data && (cfgResult.data.share === "auto" || Flag.OPENCODE_AUTO_SHARE || args.share)) {
        const shareResult = await sdk.session.share({ sessionID }).catch((error) => {
          if (error instanceof Error && error.message.includes("disabled")) {
            UI.println(UI.Style.TEXT_DANGER_BOLD + "!  " + error.message)
          }
          return { error }
        })
        if (!shareResult.error && "data" in shareResult && shareResult.data?.share?.url) {
          UI.println(UI.Style.TEXT_INFO_BOLD + "~  " + shareResult.data.share.url)
        }
      }

      return await execute(sdk, sessionID)
    }

    await bootstrap(process.cwd(), async () => {
      const server = Server.listen({ port: args.port ?? 0, hostname: "127.0.0.1" })
      const sdk = createOpencodeClient({ baseUrl: `http://${server.hostname}:${server.port}` })

      if (args.command) {
        const exists = await Command.get(args.command)
        if (!exists) {
          server.stop()
          UI.error(`Command "${args.command}" not found`)
          process.exit(1)
        }
      }

      const sessionID = await (async () => {
        if (args.continue) {
          const result = await sdk.session.list()
          return result.data?.find((s) => !s.parentID)?.id
        }
        if (args.session) return args.session

        const title =
          args.title !== undefined
            ? args.title === ""
              ? message.slice(0, 50) + (message.length > 50 ? "..." : "")
              : args.title
            : undefined

        const result = await sdk.session.create(title ? { title } : {})
        return result.data?.id
      })()

      if (!sessionID) {
        server.stop()
        UI.error("Session not found")
        process.exit(1)
      }

      const cfgResult = await sdk.config.get()
      if (cfgResult.data && (cfgResult.data.share === "auto" || Flag.OPENCODE_AUTO_SHARE || args.share)) {
        const shareResult = await sdk.session.share({ sessionID }).catch((error) => {
          if (error instanceof Error && error.message.includes("disabled")) {
            UI.println(UI.Style.TEXT_DANGER_BOLD + "!  " + error.message)
          }
          return { error }
        })
        if (!shareResult.error && "data" in shareResult && shareResult.data?.share?.url) {
          UI.println(UI.Style.TEXT_INFO_BOLD + "~  " + shareResult.data.share.url)
        }
      }

      await execute(sdk, sessionID)
      server.stop()
    })
  },
})
