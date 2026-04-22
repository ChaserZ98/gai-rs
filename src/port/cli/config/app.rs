use anyhow::Result;
use config::{ConfigError, Map, Source, Value, ValueKind};
use serde::Deserialize;
use sys_locale::get_locale;
use tracing::level_filters::LevelFilter;

use crate::port::cli::config::{ModelProviderConfig, TemplateConfig};

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    #[serde(deserialize_with = "AppConfig::deserialize_log_level")]
    pub log_level: LevelFilter,
    /// Maximum number of files to include in the diff analysis
    pub max_files: usize,
    /// Maximum number of diff lines to include per file
    pub max_diff_lines: usize,
    /// Model provider configuration
    pub model_provider: ModelProviderConfig,
    /// Template configuration
    pub template: TemplateConfig,
    /// Whether to stage all unstaged changes
    pub add_unstaged: bool,
    /// Whether to ignore commit
    pub dry_run: bool,
    /// Whether to commit without confirm
    pub no_confirm: bool,
}

impl AppConfig {
    fn deserialize_log_level<'de, D>(deserializer: D) -> Result<LevelFilter, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse::<LevelFilter>().map_err(serde::de::Error::custom)
    }
    fn default_log_level_filter() -> LevelFilter {
        LevelFilter::INFO
    }
    fn default_max_files() -> usize {
        10
    }
    fn default_max_diff_lines() -> usize {
        50
    }
    fn default_add_unstaged() -> bool {
        false
    }
    fn default_dry_run() -> bool {
        false
    }
    fn default_no_confirm() -> bool {
        false
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            no_confirm: Self::default_no_confirm(),
            dry_run: Self::default_dry_run(),
            add_unstaged: Self::default_add_unstaged(),
            log_level: Self::default_log_level_filter(),
            max_files: Self::default_max_files(),
            max_diff_lines: Self::default_max_diff_lines(),
            model_provider: ModelProviderConfig::default(),
            template: TemplateConfig::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemDefaults {
    /// System default language. map to [template.default.language](`crate::config::DefaultTemplateConfig::language`) in [`AppConfig`]
    pub language: String,
}

impl SystemDefaults {
    fn get_system_local() -> String {
        get_locale().unwrap_or("en".to_string())
    }
}

impl Default for SystemDefaults {
    fn default() -> Self {
        let locale = Self::get_system_local();
        Self { language: locale }
    }
}

impl Source for SystemDefaults {
    fn clone_into_box(&self) -> Box<dyn Source + Send + Sync> {
        Box::new(self.clone())
    }

    fn collect(&self) -> Result<Map<String, Value>, ConfigError> {
        let mut map = Map::new();
        let locale = self.language.clone();
        map.insert(
            "template.default.language".to_string(),
            Value::new(None, ValueKind::String(locale)),
        );

        Ok(map)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use anyhow::Context;

    use crate::root_include_str;

    use super::*;

    #[test]
    fn test_default_config_file() -> Result<()> {
        let default_config_file =
            serde_saphyr::from_str::<AppConfig>(root_include_str!("assets/config/default.yaml"))
                .context("failed to parse default config file")?;

        let default_config = AppConfig::default();
        assert_eq!(
            default_config_file, default_config,
            "default config file should match default config"
        );

        Ok(())
    }
}
