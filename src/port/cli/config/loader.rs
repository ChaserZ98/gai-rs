use anyhow::Result;

use crate::port::cli::{
    CliArgs,
    config::{AppConfig, AppConfigBuilder},
};

#[derive(Debug)]
pub struct AppConfigLoader {
    args: CliArgs,
}

impl AppConfigLoader {
    pub fn new(args: CliArgs) -> Self {
        Self { args }
    }
    pub fn load(self) -> Result<AppConfig> {
        let mut config_builder = AppConfigBuilder::new();

        // Default configuration
        config_builder.load_default_config();

        // System default configuration
        config_builder.load_system_default_config();

        // user level configuration
        config_builder.load_user_config();

        // project level configuration
        config_builder.load_project_config();

        // command line path configuration
        if let Some(config_file) = &self.args.global_opts.config {
            config_builder.load_cli_path_config(config_file);
        }

        // environment variables
        config_builder.load_env();

        // command line arguments
        config_builder.load_cli_override(&self.args)?;

        let config = config_builder.build()?.try_deserialize()?;

        Ok(config)
    }
}
