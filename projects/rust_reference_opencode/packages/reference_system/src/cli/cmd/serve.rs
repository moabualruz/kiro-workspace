use clap::{Arg, Command};
use crate::server::server::Server;
use crate::cli::cmd::cmd;

pub struct ServeCommand;

impl crate::cli::cmd::CommandModule<(), ServeArgs> for ServeCommand {
    fn command(&self) -> Command {
        Command::new("serve")
            .about("starts a headless opencode server")
            .arg(
                Arg::new("port")
                    .short('p')
                    .long("port")
                    .help("port to listen on")
                    .default_value("0")
            )
            .arg(
                Arg::new("hostname")
                    .long("hostname")
                    .help("hostname to listen on")
                    .default_value("127.0.0.1")
            )
    }

    fn handler(&self, args: &clap::ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let hostname = args.get_one::<String>("hostname").unwrap();
        let port: u16 = args.get_one::<String>("port").unwrap().parse()?;

        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(async {
            let server = Server::listen(port, hostname).await?;
            println!("opencode server listening on http://{}:{}", server.hostname(), server.port());

            // Wait indefinitely
            std::future::pending::<()>().await;
            server.stop().await?;
            Ok(())
        })
    }
}

#[derive(Debug)]
pub struct ServeArgs {
    pub port: u16,
    pub hostname: String,
}
