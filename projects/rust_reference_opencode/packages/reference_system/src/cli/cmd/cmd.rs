use clap::{Command, ArgMatches};

pub trait CommandModule<T, U> {
    fn command(&self) -> Command;
    fn handler(&self, args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

pub fn cmd<T, U, C: CommandModule<T, U>>(command_module: C) -> C {
    command_module
}
