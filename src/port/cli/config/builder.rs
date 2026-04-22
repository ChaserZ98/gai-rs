use std::{
    env,
    path::{Path, PathBuf},
};

use anyhow::Result;
use config::{
    Config, ConfigBuilder, Environment, File, FileFormat, Source, Value, builder::DefaultState,
};

use crate::{
    port::cli::{CliArgs, Commands, config::SystemDefaults},
    root_include_str,
};

#[derive(Debug, Default)]
pub struct AppConfigBuilder {
    inner: ConfigBuilder<DefaultState>,
}

impl AppConfigBuilder {
    pub fn new() -> Self {
        Self {
            inner: Config::builder(),
        }
    }
    pub fn load_default_config(&mut self) {
        self.add_source(File::from_str(
            root_include_str!("assets/config/default.yaml"),
            FileFormat::Yaml,
        ));
    }
    pub fn load_system_default_config(&mut self) {
        self.add_source(SystemDefaults::default());
    }
    pub fn load_user_config(&mut self) {
        if let Some(config_dir) = dirs::config_local_dir() {
            let user_config = config_dir.join("gai").join("config.yaml");
            self.add_source(File::from(user_config).required(false));
        }
    }
    pub fn load_project_config(&mut self) {
        if let Some(project_config) = Self::find_project_config() {
            self.add_source(File::from(project_config).required(false));
        }
    }
    pub fn load_cli_path_config(&mut self, path: impl AsRef<Path>) {
        let path = path.as_ref();
        self.add_source(File::from(path).required(true));
    }
    pub fn load_env(&mut self) {
        self.add_source(
            Environment::with_prefix("GAI")
                .separator("__")
                .try_parsing(true),
        );
    }
    pub fn load_cli_override(&mut self, cli: &CliArgs) -> Result<()> {
        self.override_log_level(cli)?;
        self.override_max_files(cli)?;
        self.override_max_diff_lines(cli)?;
        self.override_model_provider_config(cli)?;
        self.override_template(cli)?;
        self.override_add_unstaged(cli)?;
        self.override_dry_run(cli)?;
        self.override_no_confirm(cli)?;
        Ok(())
    }
    /// Override [`AppConfig::log_level`] with [--verbose](`crate::args::GlobalOpts::verbose`) in [`CliArgs`]
    fn override_log_level(&mut self, cli: &CliArgs) -> Result<()> {
        let global_opts = &cli.global_opts;
        if global_opts.verbose.is_present() {
            self.set_override(
                "log_level",
                global_opts.verbose.tracing_level_filter().to_string(),
            )?;
        }

        Ok(())
    }
    /// Override [`AppConfig::max_files`] with [--max-files](`crate::args::GenerateOpts::max_files`)
    fn override_max_files(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(max_files) = generate_opts.max_files
        {
            self.set_override("max_files", max_files as u64)?;
        }

        Ok(())
    }
    /// Override [`AppConfig::max_diff_lines`] with [--max-diff-lines](`crate::args::GenerateOpts::max_diff_lines`)
    fn override_max_diff_lines(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(max_diff_lines) = generate_opts.max_diff_lines
        {
            self.set_override("max_diff_lines", max_diff_lines as u64)?;
        }

        Ok(())
    }
    // override model provider config
    /// Override [`crate::config::AppConfig::model_provider`]
    /// - type with [--provider](`crate::args::ProviderArgs::provider`)
    /// - timeout with [--timeout](`crate::args::ProviderArgs::timeout`)
    /// - model with [--model](`crate::args::GenerateOpts::model`)
    fn override_model_provider_config(&mut self, cli: &CliArgs) -> Result<()> {
        let provider_args = &cli.global_opts.provider_args;
        if let Some(provider) = provider_args.provider {
            self.set_override("model_provider.type", provider.to_string())?;
        }
        if let Some(addr) = &provider_args.addr {
            self.set_override("model_provider.addr", addr.as_str())?;
        }
        if let Some(timeout) = provider_args.timeout {
            self.set_override("model_provider.timeout", timeout)?;
        }
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(model) = &generate_opts.model
        {
            self.set_override("model_provider.model", model.as_str())?;
        }

        Ok(())
    }
    // override template config
    /// Override [`AppConfig::template`]
    /// - type with [--template-type](`crate::args::TemplateArgs::template_type`)
    /// - language with [--language](`crate::args::TemplateArgs::language`)
    /// - path with [--template-path](`crate::args::TemplateArgs::template_path`)
    fn override_template(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command {
            let template_args = &generate_opts.template_args;
            if let Some(template_type) = template_args.template_type {
                self.set_override("template.type", template_type.to_string())?;
            }
            if let Some(language) = template_args.language {
                self.set_override("template.language", language.to_string())?;
            }
            if let Some(template_path) = &template_args.template_path {
                self.set_override("template.path", template_path.display().to_string())?;
            }
        }

        Ok(())
    }
    /// Override [`AppConfig::add_unstaged`] with [--add-unstaged](`crate::args::GenerateOpts::add_unstaged`)
    fn override_add_unstaged(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(add_unstaged) = generate_opts.add_unstaged
        {
            self.set_override("add_unstaged", add_unstaged)?;
        }
        Ok(())
    }
    /// Override [`AppConfig::dry_run`] with [--dry-run](`crate::args::GenerateOpts::dry_run`)
    fn override_dry_run(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(dry_run) = generate_opts.dry_run
        {
            self.set_override("dry_run", dry_run)?;
        }
        Ok(())
    }
    /// Override [`AppConfig::no_confirm`] with [--no-confirm](`crate::args::GenerateOpts::no_confirm`)
    fn override_no_confirm(&mut self, cli: &CliArgs) -> Result<()> {
        if let Commands::Generate(generate_opts) = &cli.command
            && let Some(no_confirm) = generate_opts.no_confirm
        {
            self.set_override("no_confirm", no_confirm)?;
        }
        Ok(())
    }
    pub fn build(self) -> Result<Config> {
        let config = self.inner.build()?;
        Ok(config)
    }
    fn find_project_config() -> Option<PathBuf> {
        let mut current = env::current_dir().ok()?;

        while current.parent().is_some() {
            let candidate = current.join(".gai").join("config.yaml");
            if candidate.exists() {
                return Some(candidate);
            }
            current.pop();
        }

        None
    }
    fn add_source<T>(&mut self, source: T)
    where
        T: Source + Send + Sync + 'static,
    {
        let builder = std::mem::replace(&mut self.inner, Config::builder());
        self.inner = builder.add_source(source);
    }
    fn set_override<S, T>(&mut self, key: S, value: T) -> Result<()>
    where
        S: AsRef<str>,
        T: Into<Value>,
    {
        let builder = std::mem::replace(&mut self.inner, Config::builder());
        self.inner = builder.set_override(key, value)?;

        Ok(())
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::io::Write;

    use anyhow::Context;
    use clap_verbosity_flag::Verbosity;
    use tracing::level_filters::LevelFilter;

    use super::*;

    use crate::{
        domain::Language,
        port::cli::{
            GenerateOpts, GlobalOpts, ModelProvider, TemplateType,
            config::{
                AppConfig, CustomTemplateConfig, DefaultTemplateConfig, ModelProviderConfig,
                OllamaConfig, TemplateConfig,
            },
        },
    };

    #[test]
    fn test_app_config_builder_load_default_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();
        builder.load_default_config();

        // The default config should be added
        // We can't easily check the contents without building, but we can verify it doesn't panic
        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        let default_config = AppConfig::default();

        assert_eq!(
            config, default_config,
            "config should be equal to default config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_system_default_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();
        builder.load_system_default_config();

        let system_default = SystemDefaults::default();

        let config = builder.build().context("config build should be success")?;

        // The system default config should be added
        let template_language = config
            .get::<String>("template.default.language")
            .context("template.default.language should be set")?;

        assert_eq!(
            template_language, system_default.language,
            "template.default.language should be {} instead of {}",
            system_default.language, template_language
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_user_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();
        builder.load_default_config();
        builder.load_user_config();

        let default_config = AppConfig::default();

        // User config is optional and it does not exist in unit test so this should not fail and return default config
        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, default_config,
            "config should equal to default config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_project_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();
        builder.load_default_config();
        builder.load_project_config();

        let default_config = AppConfig::default();
        // project config is optional and it does not exist in unit test so this should not fail and return default config
        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, default_config,
            "config should equal to default config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_cli_path_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();
        builder.load_default_config();

        let mut temp_file = tempfile::NamedTempFile::with_suffix(".yaml")
            .context("create temp file should success")?;
        temp_file
            .write_all(b"log_level: trace")
            .context("temp file write should success")?;

        builder.load_cli_path_config(temp_file.path());

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        let mut target_config = AppConfig::default();
        target_config.log_level = LevelFilter::TRACE;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_env() -> Result<()> {
        let envs = [
            ("GAI__DRY_RUN", Some("true")),
            ("GAI__MAX_FILES", Some("20")),
        ];
        let config = temp_env::with_vars(envs, || {
            let mut builder = AppConfigBuilder::new();
            builder.load_default_config();
            builder.load_env();
            builder.build()
        })
        .context("config build should success")?
        .try_deserialize::<AppConfig>()
        .context("config parse should success")?;

        let mut target_config = AppConfig::default();
        target_config.dry_run = true;
        target_config.max_files = 20;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_load_cli_override() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let mut target_config = AppConfig::default();
        target_config.log_level = LevelFilter::TRACE;

        let mut global_opts = GlobalOpts::default();
        global_opts.verbose = Verbosity::new(5, 0);

        let cli = CliArgs {
            command: Commands::Generate(GenerateOpts::default()),
            global_opts,
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .load_cli_override(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_log_level() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.log_level = LevelFilter::TRACE;

        let mut global_opts = GlobalOpts::default();
        global_opts.verbose = Verbosity::new(5, 0);

        let cli = CliArgs {
            command: Commands::Generate(GenerateOpts::default()),
            global_opts,
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_log_level(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_max_files() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.max_files = 100;

        let mut generate_opts = GenerateOpts::default();
        generate_opts.max_files = Some(100);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_max_files(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_max_diff_lines() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.max_diff_lines = 100;

        let mut generate_opts = GenerateOpts::default();
        generate_opts.max_diff_lines = Some(100);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_max_diff_lines(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_model_provider_config() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.model_provider = ModelProviderConfig::Ollama(OllamaConfig {
            model: String::from("test_model"),
            addr: String::from("test_addr"),
            timeout: 10,
        });

        let mut generate_opts = GenerateOpts::default();
        generate_opts.model = Some(String::from("test_model"));
        let mut global_opts = GlobalOpts::default();
        global_opts.provider_args.provider = Some(ModelProvider::Ollama);
        global_opts.provider_args.addr = Some(String::from("test_addr"));
        global_opts.provider_args.timeout = Some(10);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts,
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_model_provider_config(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_template() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.template = TemplateConfig::Custom(CustomTemplateConfig {
            path: String::from("test_path"),
        });

        let mut generate_opts = GenerateOpts::default();
        generate_opts.template_args.template_type = Some(TemplateType::Custom);
        generate_opts.template_args.template_path = Some(PathBuf::from("test_path"));

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        builder
            .override_template(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );

        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.template = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::SimplifiedChinese,
        });

        let mut generate_opts = GenerateOpts::default();
        generate_opts.template_args.template_type = Some(TemplateType::Default);
        generate_opts.template_args.language = Some(Language::SimplifiedChinese);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        builder
            .override_template(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );

        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_add_unstaged() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.add_unstaged = true;

        let mut generate_opts = GenerateOpts::default();
        generate_opts.add_unstaged = Some(true);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_add_unstaged(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_dry_run() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.dry_run = true;

        let mut generate_opts = GenerateOpts::default();
        generate_opts.dry_run = Some(true);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_dry_run(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }

    #[test]
    fn test_app_config_builder_override_no_confirm() -> Result<()> {
        let mut builder = AppConfigBuilder::new();

        let default_config = AppConfig::default();
        let mut target_config = AppConfig::default();
        target_config.no_confirm = true;

        let mut generate_opts = GenerateOpts::default();
        generate_opts.no_confirm = Some(true);

        let cli = CliArgs {
            command: Commands::Generate(generate_opts),
            global_opts: GlobalOpts::default(),
        };

        builder.load_default_config();
        // This should not panic even with minimal cli args
        builder
            .override_no_confirm(&cli)
            .context("load cli override should success")?;

        let config = builder
            .build()
            .context("config build should success")?
            .try_deserialize::<AppConfig>()
            .context("config parse should success")?;

        assert_eq!(
            config, target_config,
            "config should equal to target config"
        );
        assert_ne!(
            config, default_config,
            "config should not equal to default config"
        );
        Ok(())
    }
}
