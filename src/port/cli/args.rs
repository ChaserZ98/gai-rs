use std::{fmt::Display, path::PathBuf};

use clap::{Args, Parser, Subcommand, ValueEnum, builder::styling};
use clap_verbosity_flag::{ErrorLevel, Verbosity};
use console::style;

use crate::{domain::Language, port::cli::Indentable};

#[derive(Debug, Clone)]
pub struct Example {
    pub title: String,
    pub command: String,
}

impl Example {
    pub fn new(title: impl Into<String>, command: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            command: command.into(),
        }
    }
}

/// Command-line arguments for gai
///
/// This tool generates AI-powered commit messages by analyzing your staged changes.
#[derive(Parser, Debug)]
#[command(
    name = Self::name(),
    about = Self::about(),
    long_about = Self::long_about(),
    version,
    styles = Self::get_styles(),
)]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Commands,
    #[command(flatten)]
    pub global_opts: GlobalOpts,
}

impl CliArgs {
    fn name() -> &'static str {
        "gai"
    }
    fn description() -> String {
        let description = env!("CARGO_PKG_DESCRIPTION");
        String::from(description)
    }
    fn about() -> String {
        let mut res = String::new();
        res.push_str(&format!("{}\n\n", Self::description()));
        res.push_str("For more details, use --help.");
        res
    }
    fn long_about() -> String {
        let mut res = String::new();
        res.push_str(&format!("{}\n\n", Self::description()));
        let examples = Self::usage_examples()
            .into_iter()
            .map(|example| {
                let command_header = "$ ";
                let example_string = format!(
                    "{}\n{}{}",
                    style(example.title).bold(),
                    style(command_header).yellow(),
                    style(example.command).dim()
                );
                example_string.indent("    ", "  * ")
            })
            .collect::<Vec<String>>()
            .join("\n\n");
        res.push_str(&format!(
            "{}\n\n{}",
            style("Usage Examples:").green().bold(),
            examples
        ));
        res
    }
    fn usage_examples() -> Vec<Example> {
        let examples = vec![
            Example::new("Basic usage (staged changes only)", "gai generate"),
            Example::new(
                "Stage all changes before commiting",
                "gai generate --add-unstaged",
            ),
            Example::new(
                "Preview commit message without commiting",
                "gai generate --dry-run",
            ),
            Example::new("Use a specific AI model", "gai generate --model llama3"),
            Example::new(
                "Show verbose output for debugging",
                "gai generate --verbose",
            ),
            Example::new(
                "Use a custom prompt template",
                "gai generate --template ./my-prompt.txt",
            ),
            Example::new(
                "Increase diff context for better messages",
                "gai generate --max-files 20 --max-diff-lines 100",
            ),
            Example::new(
                "Run with custom Ollama address",
                "gai generate --addr http://ollama.test.com",
            ),
            Example::new("List available AI models", "gai list-models"),
        ];
        examples
    }
    fn get_styles() -> styling::Styles {
        styling::Styles::styled()
            .header(styling::AnsiColor::Green.on_default().bold())
            .usage(styling::AnsiColor::Green.on_default().bold())
            .literal(styling::AnsiColor::Blue.on_default().bold())
            .placeholder(styling::AnsiColor::Cyan.on_default())
    }
}

#[derive(Debug, Args, Default)]
pub struct GlobalOpts {
    /// Config file to use
    ///
    /// Example: --config config.yaml
    #[arg(
        short,
        long,
        value_name = "CONFIG_FILE",
        global = true,
        verbatim_doc_comment
    )]
    pub config: Option<PathBuf>,
    #[command(flatten)]
    pub provider_args: ProviderArgs,
    #[command(flatten)]
    pub verbose: Verbosity<ErrorLevel>,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
#[value(rename_all = "lowercase")]
pub enum ModelProvider {
    Ollama,
}

impl Display for ModelProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let res = match self {
            Self::Ollama => "ollama",
        };
        write!(f, "{}", res)
    }
}

#[derive(Debug, Args, Default)]
pub struct ProviderArgs {
    /// AI provider to use
    ///
    /// Example: --provider ollama
    #[arg(
        short,
        long,
        value_enum,
        value_name = "PROVIDER",
        help_heading = "Model Options",
        global = true
    )]
    pub provider: Option<ModelProvider>,
    /// AI provider base URL
    ///
    /// Example:
    /// --addr http://ollama.test.com
    #[arg(
        long,
        value_name = "ADDRESS",
        help_heading = "Model Options",
        global = true
    )]
    pub addr: Option<String>,
    /// Timeout for AI generation in seconds
    ///
    /// Default: 60
    #[arg(
        short,
        long,
        value_name = "SECONDS",
        help_heading = "Model Options",
        global = true
    )]
    pub timeout: Option<u64>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// List all available models from the model provider
    #[command(visible_alias = "ls")]
    ListModels,
    /// Generate a commit message for all staged changes of the current branch
    #[command(visible_alias = "gen")]
    Generate(GenerateOpts),
}

impl Commands {
    pub fn command_type(&self) -> CommandType {
        match self {
            Commands::ListModels => CommandType::ListModels,
            Commands::Generate(_) => CommandType::Generate,
        }
    }
    pub fn as_generate(&self) -> Option<&GenerateOpts> {
        match self {
            Commands::Generate(opts) => Some(opts),
            _ => None,
        }
    }

    pub fn to_generate(&self) -> Option<GenerateOpts> {
        match self {
            Commands::Generate(opts) => Some(opts.clone()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandType {
    ListModels,
    Generate,
}

#[derive(Debug, Args, Default, Clone)]
pub struct GenerateOpts {
    /// AI model to use for commit message generation
    ///
    /// If not specified, the tool will use the value from the config file,
    /// or 'gemma3:4b' as the final default.
    ///
    /// Examples:
    /// --model llama3
    /// -m mistrals
    #[arg(short, long, value_name = "MODEL", help_heading = "Model Options")]
    pub model: Option<String>,
    /// Show the git analysis and generated commit message without committing
    ///
    /// This is useful for previewing what the commit would look like.
    /// Combine with --verbose to see the full prompt sent to the AI.
    ///
    /// Example:
    ///   --dry-run
    #[arg(short, long, help_heading = "Debug Options", num_args = 0..=1, default_missing_value = "true")]
    pub dry_run: Option<bool>,
    /// Maximum number of files to include in the diff analysis
    ///
    /// Limits the number of files processed to prevent very large diffs.
    /// Files are processed in the order they appear in git status.
    ///
    /// Example:
    ///   --max-files 20
    #[arg(short = 'f', long, value_name = "COUNT", help_heading = "Diff Options")]
    pub max_files: Option<usize>,
    /// Maximum number of diff lines to include per file
    ///
    /// Limits the size of diffs to prevent excessive context. If a diff is
    /// larger than this, it will be truncated with a note.
    ///
    /// Example:
    ///   --max-diff-lines 100
    #[arg(short = 'l', long, value_name = "LINES", help_heading = "Diff Options")]
    pub max_diff_lines: Option<usize>,
    /// Automatically stage all unstaged changes before generating commit message
    ///
    /// This is equivalent to running 'git add .' before generating the commit.
    ///
    /// Example:
    ///   --add-unstaged
    #[arg(
        short,
        long,
        help_heading = "Staging Options",
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub add_unstaged: Option<bool>,
    /// Ignore confirmation and commit changes directly
    ///
    /// By default, the tool will ask for user confirmation to commit changes.
    ///
    /// Use this flag to ignore the confirmation and commit directly.
    ///
    /// Note: This flag will take no effect if --dry-run is set.
    ///
    /// Example:
    ///   --no-confirm
    #[arg(
        short = 'y',
        long,
        help = "ignore confirmation and commit directly",
        help_heading = "Commit Options",
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub no_confirm: Option<bool>,
    // #[command(flatten)]
    // pub provider_args: ProviderArgs,
    #[command(flatten)]
    pub template_args: TemplateArgs,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
#[value(rename_all = "lowercase")]
pub enum TemplateType {
    Default,
    Custom,
}

impl Display for TemplateType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TemplateType::Default => write!(f, "default"),
            TemplateType::Custom => write!(f, "custom"),
        }
    }
}

#[derive(Debug, Args, Default, Clone)]
pub struct TemplateArgs {
    /// Type of template to use for commit message generation
    /// (default: default)
    ///
    /// Example:
    ///   --template-type custom
    #[arg(long, help_heading = "Template Options", value_name = "TEMPLATE TYPE")]
    pub template_type: Option<TemplateType>,
    /// Language to use for the prompt and commit message
    ///
    /// This only set the language for the default prompt template.
    ///
    /// Default is system langauge.
    /// If the system language is not supported, the tool will fall back to English.
    ///
    /// Note: This flag will only take effect if --template-type is set to default.
    ///
    /// Example:
    ///
    /// --language en       # English
    ///
    /// --language zh-CN    # Simplified Chinese
    ///
    /// --language zh-Hant  # Traditional Chinese
    #[arg(
        long = "language",
        help = "Language to use for the commit message (default: en)",
        help_heading = "Template Options",
        value_name = "LANGUAGE"
    )]
    pub language: Option<Language>,
    /// Path to a custom prompt template file
    ///
    /// The template should be a text file that will be used to generate the
    /// prompt sent to the AI. Use placeholder {CONTEXT} for the change summary.
    ///
    /// Note: This flag will only take effect if --template-type is set to custom.
    ///
    /// Example:
    ///   --template ./custom-prompt-template.txt
    #[arg(long, value_name = "FILE", help_heading = "Template Options")]
    pub template_path: Option<PathBuf>,
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use anyhow::{Context, Result};
    use clap::error::{ContextKind, ErrorKind};
    use rstest::{fixture, rstest};
    use tracing::level_filters::LevelFilter;

    use super::*;

    #[derive(Debug, Clone)]
    struct CommandBuilder {
        inner: Vec<String>,
    }

    impl Default for CommandBuilder {
        fn default() -> Self {
            Self {
                inner: vec!["gai".to_string()],
            }
        }
    }

    impl CommandBuilder {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_subcommand(mut self, subcommand: &str) -> Self {
            self.inner.push(subcommand.to_string());
            self
        }

        pub fn with_arg(mut self, name: &str, value: Option<&str>) -> Self {
            self.inner.push(name.to_string());
            if let Some(value) = value {
                self.inner.push(value.to_string());
            }
            self
        }

        pub fn build(self) -> Vec<String> {
            self.inner
        }
    }

    #[fixture]
    fn base_command() -> CommandBuilder {
        CommandBuilder::new()
    }

    #[fixture]
    fn valid_ollama_address() -> String {
        "http://ollama.test.com".into()
    }

    #[fixture]
    fn valid_timeout() -> u64 {
        30
    }

    #[fixture]
    fn valid_model() -> String {
        "qwen3".into()
    }

    // test subcommand
    /// subcommand [`Commands`]
    mod subcommand {
        use super::*;

        mod list_models {
            use super::*;

            #[rstest]
            #[test]
            fn test_list_models_long_form(base_command: CommandBuilder) -> Result<()> {
                let command = base_command.with_subcommand("list-models").build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let command_type = cli.command.command_type();
                assert_eq!(
                    command_type,
                    CommandType::ListModels,
                    "command type should be {:?}",
                    CommandType::ListModels
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_list_models_alias_ls(base_command: CommandBuilder) -> Result<()> {
                let command = base_command.with_subcommand("ls").build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let command_type = cli.command.command_type();
                assert_eq!(
                    command_type,
                    CommandType::ListModels,
                    "command type should be {:?}",
                    CommandType::ListModels
                );
                Ok(())
            }
        }

        mod generate {
            use super::*;

            #[rstest]
            #[test]
            fn test_generate_long_form(base_command: CommandBuilder) -> Result<()> {
                let command = base_command.with_subcommand("generate").build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let command_type = cli.command.command_type();
                assert_eq!(
                    command_type,
                    CommandType::Generate,
                    "command type should be generate"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_generate_alias_gen(base_command: CommandBuilder) -> Result<()> {
                let command = base_command.with_subcommand("gen").build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let command_type = cli.command.command_type();
                assert_eq!(
                    command_type,
                    CommandType::Generate,
                    "command type should be generate"
                );
                Ok(())
            }
        }

        #[rstest]
        #[test]
        fn test_invalid_subcommand(base_command: CommandBuilder) -> Result<()> {
            let invalid_subcommand = "invalid";
            let command = base_command.with_subcommand(invalid_subcommand).build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let target_err_kind = ErrorKind::InvalidSubcommand;
            let err_kind = err.kind();
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let err_subcommand = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidSubcommand)
                .map(|(_, v)| v.to_string())
                .context("invalid subcommand should be present in err")?;
            assert_eq!(
                err_subcommand, invalid_subcommand,
                "invalid subcommand should be {invalid_subcommand} instead of {err_subcommand}"
            );
            Ok(())
        }
    }

    // global options
    /// Test verbose argument [`GlobalOpts::config`]
    mod config_file {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(base_command: CommandBuilder) -> Result<()> {
            let command = base_command.with_subcommand("list-models").build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            assert!(
                cli.global_opts.config.is_none(),
                "config file should not be present"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(base_command: CommandBuilder) -> Result<()> {
            let value = PathBuf::from("./config.yaml");
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--config", Some(&value.to_string_lossy()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            assert!(
                cli.global_opts.config.is_some(),
                "config file should be present"
            );
            let path = cli.global_opts.config.unwrap();
            assert_eq!(
                path,
                value,
                "config file path should be {} instead of {}",
                value.display(),
                path.display()
            );

            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form(base_command: CommandBuilder) -> Result<()> {
            let value = PathBuf::from("./config.yaml");
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-c", Some(&value.to_string_lossy()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            assert!(
                cli.global_opts.config.is_some(),
                "config file should be present"
            );
            let path = cli.global_opts.config.unwrap();
            assert_eq!(
                path,
                value,
                "config file path should be {} instead of {}",
                value.display(),
                path.display()
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid(base_command: CommandBuilder) -> Result<()> {
            let target_arg = "--config <CONFIG_FILE>";
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--config", None)
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_arg = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_arg, target_arg,
                "invalid arg {invalid_arg} should be {target_arg}"
            );
            Ok(())
        }
    }

    /// Test verbose argument [`GlobalOpts::verbose`]
    mod verbose_level {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(base_command: CommandBuilder) -> Result<()> {
            let command = base_command.with_subcommand("list-models").build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::ERROR,
                "Verbose level should be ERROR instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_quiet_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--quiet", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::OFF,
                "Verbose level should be OFF instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_quiet_short_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-q", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::OFF,
                "Verbose level should be OFF instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_warn_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--verbose", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::WARN,
                "Verbose level should be WARN instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_warn_short_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-v", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::WARN,
                "Verbose level should be WARN instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_info_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::INFO,
                "Verbose level should be INFO instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_info_short_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-vv", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::INFO,
                "Verbose level should be INFO instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_debug_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::DEBUG,
                "Verbose level should be DEBUG instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_debug_short_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-vvv", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::DEBUG,
                "Verbose level should be DEBUG instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_trace_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::TRACE,
                "Verbose level should be TRACE instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_trace_short_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-vvvv", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::TRACE,
                "Verbose level should be TRACE instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_more_verbose_than_trace_long_form(base_command: CommandBuilder) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .with_arg("--verbose", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::TRACE,
                "Verbose level should be TRACE instead of {level}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_more_verbose_than_trace_level_short_form(
            base_command: CommandBuilder,
        ) -> Result<()> {
            let command = base_command
                .with_subcommand("list-models")
                .with_arg("-vvvvv", None)
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let level = cli.global_opts.verbose.tracing_level_filter();
            assert_eq!(
                level,
                LevelFilter::TRACE,
                "Verbose level should be TRACE instead of {level}"
            );
            Ok(())
        }
    }

    /// Test provider arguments [`GlobalOpts::provider_args`]
    mod provider_args {
        use super::*;

        #[rstest]
        #[test]
        fn test_default_provider_args(base_command: CommandBuilder) -> Result<()> {
            let command = base_command.with_subcommand("list-models").build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            assert!(
                cli.global_opts.provider_args.provider.is_none(),
                "provider should not be present"
            );
            assert!(
                cli.global_opts.provider_args.addr.is_none(),
                "addr should not be present"
            );
            assert!(
                cli.global_opts.provider_args.timeout.is_none(),
                "timeout should not be present"
            );
            Ok(())
        }

        mod provider {
            use super::*;

            #[rstest]
            #[test]
            fn test_long_form(base_command: CommandBuilder) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("--provider", Some("ollama"))
                    .build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let provider = cli
                    .global_opts
                    .provider_args
                    .provider
                    .context("provider should be present")?;
                assert_eq!(
                    provider,
                    ModelProvider::Ollama,
                    "provider should be Ollama instead of {provider}"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_short_form(base_command: CommandBuilder) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("-p", Some("ollama"))
                    .build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let provider = cli
                    .global_opts
                    .provider_args
                    .provider
                    .context("provider shout be present")?;
                assert_eq!(
                    provider,
                    ModelProvider::Ollama,
                    "provider should be Ollama instead of {provider}"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_invalid_value(base_command: CommandBuilder) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("--provider", Some("invalid"))
                    .build();
                let err = CliArgs::try_parse_from(command)
                    .err()
                    .context("cli parse should fail")?;
                let err_kind = err.kind();
                let target_err_kind = ErrorKind::InvalidValue;
                assert_eq!(
                    err_kind, target_err_kind,
                    "error kind should be {target_err_kind} instead of {err_kind}"
                );
                let target_invalid_context = "--provider <PROVIDER>";
                let invalid_context = err
                    .context()
                    .find(|(k, _)| *k == ContextKind::InvalidArg)
                    .map(|(_, v)| v.to_string())
                    .context("invalid arg should be present in err")?;
                assert_eq!(
                    invalid_context, target_invalid_context,
                    "invalid context should be {} instead of {}",
                    target_invalid_context, invalid_context
                );
                Ok(())
            }
        }

        mod addr {
            use super::*;

            #[rstest]
            #[test]
            fn test_long_form(
                base_command: CommandBuilder,
                #[from(valid_ollama_address)] addr: String,
            ) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("--addr", Some(&addr))
                    .build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let parsed_addr = cli
                    .global_opts
                    .provider_args
                    .addr
                    .context("addr should be present")?;
                assert_eq!(
                    parsed_addr, addr,
                    "addr should be {} instead of {}",
                    addr, parsed_addr
                );
                Ok(())
            }
        }

        mod timeout {
            use super::*;

            #[rstest]
            #[test]
            fn test_long_form(
                base_command: CommandBuilder,
                #[from(valid_timeout)] timeout: u64,
            ) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("--timeout", Some(&timeout.to_string()))
                    .build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let provider_args = cli.global_opts.provider_args;
                assert!(
                    provider_args.provider.is_none(),
                    "provider should not be present"
                );
                assert!(provider_args.timeout.is_some(), "timeout should be present");
                let parsed_timeout = provider_args.timeout.unwrap();
                assert_eq!(
                    parsed_timeout, timeout,
                    "timeout should be {timeout} instead of {parsed_timeout}"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_short_form(
                base_command: CommandBuilder,
                #[from(valid_timeout)] timeout: u64,
            ) -> Result<()> {
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("-t", Some(&timeout.to_string()))
                    .build();
                let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
                let provider_args = cli.global_opts.provider_args;
                assert!(
                    provider_args.provider.is_none(),
                    "provider should not be present"
                );
                assert!(provider_args.timeout.is_some(), "timeout should be present");
                let parsed_timeout = provider_args.timeout.unwrap();
                assert_eq!(
                    parsed_timeout, timeout,
                    "timeout should be {timeout} instead of {parsed_timeout}"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_invalid_value(base_command: CommandBuilder) -> Result<()> {
                let target_invalid_context = "--timeout <SECONDS>";
                let command = base_command
                    .with_subcommand("list-models")
                    .with_arg("--timeout", Some("invalid"))
                    .build();
                let err = CliArgs::try_parse_from(command)
                    .err()
                    .context("cli parse should fail")?;
                let err_kind = err.kind();
                let target_err_kind = ErrorKind::ValueValidation;
                assert_eq!(
                    err_kind, target_err_kind,
                    "error kind should be {target_err_kind} instead of {err_kind}"
                );
                let invalid_arg = err
                    .context()
                    .find(|(k, _)| *k == ContextKind::InvalidArg)
                    .map(|(_, v)| v.to_string())
                    .context("invalid arg should be present in err")?;
                assert_eq!(
                    invalid_arg, target_invalid_context,
                    "invalid arg {invalid_arg} should be {target_invalid_context}"
                );
                Ok(())
            }
        }
    }

    // test generate arguments

    #[fixture]
    fn generate_command(base_command: CommandBuilder) -> CommandBuilder {
        base_command.with_subcommand("generate")
    }

    /// Test model argument [`GenerateOpts::model`]
    mod model {
        use super::*;

        #[rstest]
        #[test]
        fn test_long_form(
            generate_command: CommandBuilder,
            #[from(valid_model)] model: String,
        ) -> Result<()> {
            let command = generate_command.with_arg("--model", Some(&model)).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let parsed_model = generate_opts.model.context("model should be present")?;
            assert_eq!(
                parsed_model, model,
                "model should be {model} instead of {parsed_model}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form(
            generate_command: CommandBuilder,
            #[from(valid_model)] model: String,
        ) -> Result<()> {
            let command = generate_command.with_arg("-m", Some(&model)).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let parsed_model = generate_opts.model.context("model should be present")?;
            assert_eq!(
                parsed_model, model,
                "model should be {model} instead of {parsed_model}"
            );
            Ok(())
        }
    }

    /// Test dry-run argument [`GenerateOpts::dry_run`]
    mod dry_run {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let dry_run = generate_opts.dry_run;
            assert!(dry_run.is_none(), "dry_run should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form_without_value(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("--dry-run", None).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let dry_run = generate_opts.dry_run.context("dry_run should be present")?;
            assert!(dry_run, "dry_run should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form_without_value(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("-d", None).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let dry_run = generate_opts.dry_run.context("dry_run should be present")?;
            assert!(dry_run, "dry_run should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_true(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("--dry-run", Some("true")).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let dry_run = generate_opts.dry_run.context("dry_run should be present")?;
            assert!(dry_run, "dry_run should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_false(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command
                .with_arg("--dry-run", Some("false"))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let dry_run = generate_opts.dry_run.context("dry_run should be present")?;
            assert!(!dry_run, "dry_run should be false");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--dry-run [<DRY_RUN>]";
            let value = "invalid";
            let command = generate_command.with_arg("--dry-run", Some(value)).build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test max-files argument [`GenerateOpts::max_files`]
    mod max_files {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_files = generate_opts.max_files;
            assert!(max_files.is_none(), "max_files should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(generate_command: CommandBuilder) -> Result<()> {
            let value = 20;
            let command = generate_command
                .with_arg("--max-files", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_files = generate_opts
                .max_files
                .context("max_files should be present")?;
            assert_eq!(
                max_files, value,
                "max_files should be {value} instead of {max_files}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form(generate_command: CommandBuilder) -> Result<()> {
            let value = 20;
            let command = generate_command
                .with_arg("-f", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_files = generate_opts
                .max_files
                .context("max_files should be present")?;
            assert_eq!(
                max_files, value,
                "max_files should be {value} instead of {max_files}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_empty_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--max-files <COUNT>";
            let command = generate_command.with_arg("--max-files", None).build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--max-files <COUNT>";
            let value = "invalid";
            let command = generate_command
                .with_arg("--max-files", Some(value))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::ValueValidation;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test max-diff-lines argument [`GenerateOpts::max_diff_lines`]
    mod max_diff_lines {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_diff_lines = generate_opts.max_diff_lines;
            assert!(
                max_diff_lines.is_none(),
                "max-diff-lines should not be present"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(generate_command: CommandBuilder) -> Result<()> {
            let value = 100;
            let command = generate_command
                .with_arg("--max-diff-lines", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_diff_lines = generate_opts
                .max_diff_lines
                .context("max_diff_lines should be present")?;
            assert_eq!(
                max_diff_lines, value,
                "max_diff_lines should be {value} instead of {max_diff_lines}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form(generate_command: CommandBuilder) -> Result<()> {
            let value = 100;
            let command = generate_command
                .with_arg("-l", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let max_diff_lines = generate_opts
                .max_diff_lines
                .context("max_diff_lines should be present")?;
            assert_eq!(
                max_diff_lines, value,
                "max_diff_lines should be {value} instead of {max_diff_lines}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_empty_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--max-diff-lines <LINES>";
            let command = generate_command.with_arg("--max-diff-lines", None).build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--max-diff-lines <LINES>";
            let command = generate_command
                .with_arg("--max-diff-lines", Some("invalid"))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::ValueValidation;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test add-unstaged argument [`GenerateOpts::add_unstaged`]
    mod add_unstaged {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let add_unstaged = generate_opts.add_unstaged;
            assert!(add_unstaged.is_none(), "add_unstaged should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form_without_value(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("--add-unstaged", None).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let add_unstaged = generate_opts
                .add_unstaged
                .context("add_unstaged should be present")?;
            assert!(add_unstaged, "add_unstaged should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_short_form_without_value(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("-a", None).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let add_unstaged = generate_opts
                .add_unstaged
                .context("add_unstaged should be present")?;
            assert!(add_unstaged, "add_unstaged should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_true(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command
                .with_arg("--add-unstaged", Some("true"))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let add_unstaged = generate_opts
                .add_unstaged
                .context("add_unstaged should be present")?;
            assert!(add_unstaged, "dry_run should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_false(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command
                .with_arg("--add-unstaged", Some("false"))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let add_unstaged = generate_opts
                .add_unstaged
                .context("add_unstaged should be present")?;
            assert!(!add_unstaged, "dry_run should be false");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--add-unstaged [<ADD_UNSTAGED>]";
            let command = generate_command
                .with_arg("--add-unstaged", Some("invalid"))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test no-confirm argument [`GenerateOpts::no_confirm`]
    mod no_confirm {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let no_confirm = generate_opts.no_confirm;
            assert!(no_confirm.is_none(), "no-confirm should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form_without_value(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.with_arg("--no-confirm", None).build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let no_confirm = generate_opts
                .no_confirm
                .context("no-confirm should be present")?;
            assert!(no_confirm, "no-confirm should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_true(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command
                .with_arg("--no-confirm", Some("true"))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let no_confirm = generate_opts
                .no_confirm
                .context("no-confirm should be present")?;
            assert!(no_confirm, "no-confirm should be true");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_value_false(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command
                .with_arg("--no-confirm", Some("false"))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let no_confirm = generate_opts
                .no_confirm
                .context("no-confirm should be present")?;
            assert!(!no_confirm, "no-confirm should be false");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_with_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--no-confirm [<NO_CONFIRM>]";
            let command = generate_command
                .with_arg("--no-confirm", Some("invalid"))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test template-type argument [`TemplateArgs::template_type`]
    mod template_type {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let template_type = generate_opts.template_args.template_type;
            assert!(
                template_type.is_none(),
                "template-type should not be present"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(generate_command: CommandBuilder) -> Result<()> {
            let value = TemplateType::Custom;
            let command = generate_command
                .with_arg("--template-type", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let template_type = generate_opts
                .template_args
                .template_type
                .context("template_type should be present")?;
            assert_eq!(
                template_type, value,
                "template_type should be {value} instead of {template_type}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--template-type <TEMPLATE TYPE>";
            let command = generate_command
                .with_arg("--template-type", Some("invalid"))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test language argument [`TemplateArgs::language`]
    mod language {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let language = generate_opts.template_args.language;
            assert!(language.is_none(), "language should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(generate_command: CommandBuilder) -> Result<()> {
            let value = Language::SimplifiedChinese;
            let command = generate_command
                .with_arg("--language", Some(&value.to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .as_generate()
                .context("subcommand should be generate")?;
            let language = generate_opts
                .template_args
                .language
                .context("language should be present")?;
            assert_eq!(
                language, value,
                "language should be {value} instead of {language}"
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--language <LANGUAGE>";
            let command = generate_command
                .with_arg("--language", Some("invalid"))
                .build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::ValueValidation;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test template argument [`TemplateArgs::template_path`]
    mod template_path {
        use super::*;

        #[rstest]
        #[test]
        fn test_default(generate_command: CommandBuilder) -> Result<()> {
            let command = generate_command.build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let template_path = generate_opts.template_args.template_path;
            assert!(template_path.is_none(), "template should not be present");
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_long_form(generate_command: CommandBuilder) -> Result<()> {
            let value = PathBuf::from("./custom-prompt.txt");
            let command = generate_command
                .with_arg("--template-path", Some(&value.display().to_string()))
                .build();
            let cli = CliArgs::try_parse_from(command).context("failed to parse args")?;
            let generate_opts = cli
                .command
                .to_generate()
                .context("subcommand should be generate")?;
            let template_path = generate_opts
                .template_args
                .template_path
                .context("template_path should be present")?;
            assert_eq!(
                template_path,
                value,
                "template_path should be {} instead of {}",
                value.display(),
                template_path.display()
            );
            Ok(())
        }

        #[rstest]
        #[test]
        fn test_invalid_value(generate_command: CommandBuilder) -> Result<()> {
            let target_invalid_context = "--template-path <FILE>";
            let command = generate_command.with_arg("--template-path", None).build();
            let err = CliArgs::try_parse_from(command)
                .err()
                .context("cli parse should fail")?;
            let err_kind = err.kind();
            let target_err_kind = ErrorKind::InvalidValue;
            assert_eq!(
                err_kind, target_err_kind,
                "error kind should be {target_err_kind} instead of {err_kind}"
            );
            let invalid_context = err
                .context()
                .find(|(k, _)| *k == ContextKind::InvalidArg)
                .map(|(_, v)| v.to_string())
                .context("invalid arg should be present in err")?;
            assert_eq!(
                invalid_context, target_invalid_context,
                "invalid arg {invalid_context} should be {target_invalid_context}"
            );
            Ok(())
        }
    }

    /// Test [`Commands`] helper methods
    mod commands_helper_methods {
        use super::*;

        #[fixture]
        fn list_models_commands() -> Commands {
            Commands::ListModels
        }

        #[fixture]
        fn generate_command() -> Commands {
            Commands::Generate(GenerateOpts::default())
        }

        mod command_type {
            use super::*;

            #[rstest]
            #[test]
            fn test_on_list_models(#[from(list_models_commands)] cmd: Commands) -> Result<()> {
                assert_eq!(
                    cmd.command_type(),
                    CommandType::ListModels,
                    "command type should be {:?}",
                    CommandType::ListModels
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_on_generate(#[from(generate_command)] cmd: Commands) -> Result<()> {
                assert_eq!(
                    cmd.command_type(),
                    CommandType::Generate,
                    "command type should be {:?}",
                    CommandType::Generate
                );
                Ok(())
            }
        }

        mod as_generate {
            use super::*;

            #[rstest]
            #[test]
            fn test_on_list_models(#[from(list_models_commands)] cmd: Commands) -> Result<()> {
                let res = cmd.as_generate();
                assert!(
                    res.is_none(),
                    "as_generate should return None for ListModels command"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_on_generate(#[from(generate_command)] cmd: Commands) -> Result<()> {
                let res = cmd.as_generate();
                assert!(
                    res.is_some(),
                    "as_generate should return Some for Generate command"
                );
                Ok(())
            }
        }

        mod to_generate {
            use super::*;

            #[rstest]
            #[test]
            fn test_on_list_models(#[from(list_models_commands)] cmd: Commands) -> Result<()> {
                let res = cmd.to_generate();
                assert!(
                    res.is_none(),
                    "try_into_generate should return None for ListModels command"
                );
                Ok(())
            }

            #[rstest]
            #[test]
            fn test_on_generate(#[from(generate_command)] cmd: Commands) -> Result<()> {
                let res = cmd.to_generate();
                assert!(
                    res.is_some(),
                    "try_into_generate should return Some for Generate command"
                );
                Ok(())
            }
        }
    }

    /// Test [`ModelProvider`] Display implementation
    mod model_provider_display {
        use super::*;

        #[test]
        fn test_ollama() -> Result<()> {
            let model_provider = ModelProvider::Ollama;
            let value = model_provider.to_string();
            let target_value = "ollama";
            assert_eq!(
                value, target_value,
                "ModelProvider::Ollama should display as {} instead of {}",
                target_value, value
            );
            Ok(())
        }
    }
}
