use clap::{Arg, Command, ArgMatches};
use std::collections::HashMap;
use std::io::{self, Write};
use crate::project::instance::Instance;
use crate::provider::provider::Provider;
use crate::provider::models::ModelsDev;
use crate::cli::cmd::cmd;
use crate::cli::ui::UI;

pub struct ModelsCommand;

impl crate::cli::cmd::CommandModule<(), ModelsArgs> for ModelsCommand {
    fn command(&self) -> Command {
        Command::new("models")
            .about("list all available models")
            .arg(
                Arg::new("provider")
                    .help("provider ID to filter models by")
                    .index(1)
            )
            .arg(
                Arg::new("verbose")
                    .long("verbose")
                    .help("use more verbose model output (includes metadata like costs)")
                    .action(clap::ArgAction::SetTrue)
            )
            .arg(
                Arg::new("refresh")
                    .long("refresh")
                    .help("refresh the models cache from models.dev")
                    .action(clap::ArgAction::SetTrue)
            )
    }

    fn handler(&self, args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let rt = tokio::runtime::Runtime::new()?;

        rt.block_on(async {
            if args.get_flag("refresh") {
                ModelsDev::refresh().await?;
                UI::println(&[&format!("{}{}Models cache refreshed{}", UI::Style::TEXT_SUCCESS_BOLD, UI::Style::TEXT_NORMAL)]);
            }

            let current_dir = std::env::current_dir()?;
            Instance::provide(
                &current_dir.to_string_lossy(),
                || async move {
                    let providers = Provider::list().await?;
                    let verbose = args.get_flag("verbose");

                    fn print_models(providers: &HashMap<String, crate::provider::provider::ProviderInfo>, provider_id: &str, verbose: bool) {
                        if let Some(provider) = providers.get(provider_id) {
                            let mut sorted_models: Vec<_> = provider.models.iter().collect();
                            sorted_models.sort_by(|(a, _), (b, _)| a.cmp(b));

                            for (model_id, model) in sorted_models {
                                println!("{}/{}", provider_id, model_id);
                                if verbose {
                                    if let Ok(json) = serde_json::to_string_pretty(model) {
                                        println!("{}", json);
                                    }
                                }
                            }
                        }
                    }

                    if let Some(provider_arg) = args.get_one::<String>("provider") {
                        if !providers.contains_key(provider_arg) {
                            UI::error(&format!("Provider not found: {}", provider_arg));
                            return Ok(());
                        }
                        print_models(&providers, provider_arg, verbose);
                        return Ok(());
                    }

                    let mut provider_ids: Vec<_> = providers.keys().collect();
                    provider_ids.sort_by(|a, b| {
                        let a_is_opencode = a.starts_with("opencode");
                        let b_is_opencode = b.starts_with("opencode");

                        if a_is_opencode && !b_is_opencode {
                            std::cmp::Ordering::Less
                        } else if !a_is_opencode && b_is_opencode {
                            std::cmp::Ordering::Greater
                        } else {
                            a.cmp(b)
                        }
                    });

                    for provider_id in provider_ids {
                        print_models(&providers, provider_id, verbose);
                    }

                    Ok(())
                }
            ).await
        })
    }
}

#[derive(Debug)]
pub struct ModelsArgs {
    pub provider: Option<String>,
    pub verbose: bool,
    pub refresh: bool,
}
