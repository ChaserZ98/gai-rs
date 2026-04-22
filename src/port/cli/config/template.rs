use serde::Deserialize;

use crate::domain::Language;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TemplateConfig {
    Default(DefaultTemplateConfig),
    Custom(CustomTemplateConfig),
}

impl Default for TemplateConfig {
    fn default() -> Self {
        Self::Default(DefaultTemplateConfig::default())
    }
}

impl TemplateConfig {
    pub fn as_default(&self) -> Option<&DefaultTemplateConfig> {
        match self {
            Self::Default(config) => Some(config),
            _ => None,
        }
    }
    pub fn as_custom(&self) -> Option<&CustomTemplateConfig> {
        match self {
            Self::Custom(config) => Some(config),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default, PartialEq, Eq)]
pub struct DefaultTemplateConfig {
    pub language: Language,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CustomTemplateConfig {
    pub path: String,
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use anyhow::{Context, Result};

    use super::*;

    #[test]
    fn test_default_template_config() -> Result<()> {
        let config = TemplateConfig::default();
        let default_config = config
            .as_default()
            .context("default template config type should be default")?;
        assert_eq!(
            default_config.language,
            Language::English,
            "language should be English by default"
        );
        Ok(())
    }

    #[test]
    fn test_template_config_with_default_type() -> Result<()> {
        let target_default_config = DefaultTemplateConfig {
            language: Language::SimplifiedChinese,
        };
        let config = TemplateConfig::Default(target_default_config.clone());

        // test cast to default
        let default_config = config
            .as_default()
            .context("template config type should be default")?;
        assert_eq!(
            default_config.language, target_default_config.language,
            "default config language should be {} instead of {}",
            target_default_config.language, default_config.language
        );

        // test cast to custom
        let res = config.as_custom();
        assert!(
            res.is_none(),
            "cast template config of type default to custom should fail"
        );
        Ok(())
    }

    #[test]
    fn test_template_config_with_custom_type() -> Result<()> {
        let target_custom_config = CustomTemplateConfig {
            path: String::from("./test.txt"),
        };
        let config = TemplateConfig::Custom(target_custom_config.clone());

        // test cast to custom
        let custom_config = config
            .as_custom()
            .context("template config type should be custom")?;
        assert_eq!(
            custom_config.path, target_custom_config.path,
            "custom config path should be {} instead of {}",
            target_custom_config.path, custom_config.path
        );

        // test cast to default
        let res = config.as_default();
        assert!(
            res.is_none(),
            "cast template config of type custom to default should fail"
        );
        Ok(())
    }
}
