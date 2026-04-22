use std::{env, io};

use anyhow::{Context, Result, ensure};
use clap::Parser;
use console::{Term, style};
use dialoguer::Confirm;
use tracing::debug;

use crate::{
    domain::VCS,
    infra::vcs::LocalGitVCS,
    port::cli::{
        CliArgs, CommandType, Indentable, PromptBuilder, Spinner,
        config::{AppConfig, AppConfigLoader},
    },
};

pub struct Builder;

pub struct Runner {
    config: AppConfig,
    stdout_writer: Term,
    command_type: CommandType,
}

#[derive(Debug)]
pub struct App<S> {
    state: S,
}

impl Default for App<Builder> {
    fn default() -> Self {
        Self { state: Builder }
    }
}

impl App<Builder> {
    pub fn parse(self) -> Result<App<Runner>> {
        let args = CliArgs::parse();
        let command_type = args.command.command_type();
        let config_loader = AppConfigLoader::new(args);
        let config = config_loader.load()?;
        let stdout_writer = Term::stdout();
        let app = App {
            state: Runner {
                config,
                stdout_writer,
                command_type,
            },
        };
        Ok(app)
    }
}

// public API
impl App<Runner> {
    pub async fn run(self) -> Result<()> {
        self.init_logger();
        let res = match self.state.command_type {
            CommandType::Generate => self.generate().await,
            CommandType::ListModels => self.list_models().await,
        };

        if let Err(e) = res {
            if let Some(err) = e.downcast_ref::<io::Error>()
                && err.kind() == io::ErrorKind::BrokenPipe
            {
                debug!("stdout closed by user");
                return Ok(());
            }

            return Err(e);
        }

        Ok(())
    }
}

// private API
impl App<Runner> {
    fn init_logger(&self) {
        let level = self.state.config.log_level;
        tracing_subscriber::fmt().with_max_level(level).init();
    }
    async fn list_models(self) -> Result<()> {
        let client = self.state.config.model_provider.build_client();

        ensure!(
            client.is_running().await,
            "model provider is not running. please check with your provider"
        );

        let models = client
            .list_models()
            .await
            .context("Failed to list models")?;

        if models.is_empty() {
            self.state.stdout_writer.write_line("No models founds")?;
        } else {
            let title = style("Available models:").green().bold();
            let models = models
                .into_iter()
                .map(|m| format!("- {}", m).indent("  ", "  "))
                .collect::<Vec<_>>()
                .join("\n");
            self.state
                .stdout_writer
                .write_line(&format!("{}\n{}", title, models))?;
        }

        Ok(())
    }
    async fn generate(self) -> Result<()> {
        let current_dir = env::current_dir().context("failed to get current working directory")?;

        // vcs infra (local git for now, can be extended to other vcs)
        let local_vcs = Box::new(LocalGitVCS::new(&current_dir));

        let is_vcs_repo = local_vcs
            .is_repo()
            .await
            .context("failed to check if current directory is a vcs repo")?;
        ensure!(
            is_vcs_repo,
            "current working directory is not a repo or vcs not supported (supported vcs: git)"
        );

        // Initialize components
        let model_provider_client = self.state.config.model_provider.build_client();
        let model = self.state.config.model_provider.model();

        // Ensure the model is available
        debug!("check if model {} is available...", model);
        let model_existed = model_provider_client
            .has_model(model)
            .await
            .context("failed to check model availability from model provider")?;
        ensure!(model_existed, "model {} is not available", model);

        // If --add-unstaged flag is set, stage all unstaged changes
        if self.state.config.add_unstaged {
            debug!("staging all unstaged changes...");
            let pb = Spinner::new("Stage all unstaged changes");
            pb.start();
            local_vcs
                .stage_change()
                .await
                .context("failed to stage changes")?;
            pb.finish();
        }

        // generate change summary
        debug!("generating change summary...");
        let pb = Spinner::new("Generate change summary");
        let summary = local_vcs
            .summarize_change()
            .await
            .context("failed to get change summary")?;
        pb.finish();

        let Some(summary) = summary else {
            eprintln!("no staged changes detected");
            return Ok(());
        };
        let context = summary.to_string();
        debug!("vcs commit context:\n{}", context);

        // Generate commit message
        let prompt_builder = PromptBuilder::new(self.state.config.template);
        debug!("build prompt with change summary...");
        let pb = Spinner::new("Build prompt with change summary");
        pb.start();
        let prompt = prompt_builder
            .build(&context)
            .context("failed to build prompt")?;
        pb.finish();
        debug!("generated prompt:\n{}", prompt);

        let pb = Spinner::new("Generate commit message");
        pb.start();
        let commit_message = model_provider_client
            .generate(model, &prompt)
            .await
            .context("failed to generate commit message")?;
        pb.finish();

        // Display the generated commit message
        eprintln!("\nGenerated Commit Message:");
        self.state
            .stdout_writer
            .write_line(&format!("{}", style(commit_message.trim()).green()))?;

        if self.state.config.dry_run {
            return Ok(());
        }

        // commit if --no-confirm is set, otherwise prompt for confirmation if in an interactive terminal
        // or not commit if not in an interactive terminal
        let should_commit = Self::get_should_commit(
            self.state.config.no_confirm,
            self.state.stdout_writer.is_term(),
        )?;

        if should_commit {
            debug!("committing changes...");
            local_vcs
                .commit(&commit_message)
                .await
                .context("failed to commit changes")?;
            eprintln!("commit created successfully!");
        }

        Ok(())
    }
    fn get_should_commit(no_confirm: bool, is_term: bool) -> Result<bool> {
        if no_confirm {
            return Ok(true);
        }

        if !is_term {
            return Ok(false);
        }
        let user_decision = Confirm::new()
            .with_prompt("Commit with this message?")
            .default(true)
            .interact()?;

        Ok(user_decision)
    }
}
