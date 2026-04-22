use std::fs;

use anyhow::{Context, Result};

use crate::{domain::Language, port::cli::config::TemplateConfig, root_include_str};

/// Builds optimized prompts for AI commit message generation
#[derive(Debug, Clone)]
pub struct PromptBuilder {
    template_config: TemplateConfig,
}

impl PromptBuilder {
    pub fn new(template_config: TemplateConfig) -> Self {
        Self { template_config }
    }
    fn get_template(&self) -> Result<String> {
        let template = match &self.template_config {
            TemplateConfig::Default(config) => match config.language {
                Language::English => root_include_str!("prompt/en.md").into(),
                Language::SimplifiedChinese => root_include_str!("prompt/zh-CN.md").into(),
                Language::TraditionalChinese => root_include_str!("prompt/zh-Hant.md").into(),
            },
            TemplateConfig::Custom(config) => fs::read_to_string(&config.path)
                .with_context(|| format!("failed to get custom template at {}", config.path))?,
        };

        Ok(template)
    }
    /// Build a comprehensive prompt from git information
    pub fn build(&self, context: impl AsRef<str>) -> Result<String> {
        let template = self.get_template()?;

        let summary = context.as_ref();

        let prompt = template.replace("{CONTEXT}", summary);

        Ok(prompt)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::io::Write;

    use anyhow::{Context, Result};

    use crate::port::cli::config::{CustomTemplateConfig, DefaultTemplateConfig};

    use super::*;

    #[test]
    fn test_get_template() -> Result<()> {
        let template_en = root_include_str!("prompt/en.md");
        let template_zh_cn = root_include_str!("prompt/zh-CN.md");
        let template_zh_hant = root_include_str!("prompt/zh-Hant.md");

        let template_config = TemplateConfig::default();
        let builder = PromptBuilder::new(template_config);
        let template = builder
            .get_template()
            .context("get template should success")?;
        assert_eq!(template, template_en, "template should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::English,
        });
        let builder = PromptBuilder::new(template_config);
        let template = builder
            .get_template()
            .context("get template should success")?;
        assert_eq!(template, template_en, "template should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::SimplifiedChinese,
        });
        let builder = PromptBuilder::new(template_config);
        let template = builder
            .get_template()
            .context("get template should success")?;
        assert_eq!(template, template_zh_cn, "template should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::TraditionalChinese,
        });
        let builder = PromptBuilder::new(template_config);
        let template = builder
            .get_template()
            .context("get template should success")?;
        assert_eq!(template, template_zh_hant, "template should be the same");

        let mut template_custom = tempfile::NamedTempFile::with_suffix(".md")
            .context("create temp file should success")?;
        template_custom
            .write_all(b"test")
            .context("write to temporary custom template file should success")?;
        let template_config = TemplateConfig::Custom(CustomTemplateConfig {
            path: template_custom.path().display().to_string(),
        });
        let builder = PromptBuilder::new(template_config);
        let template = builder
            .get_template()
            .context("get template should success")?;
        assert_eq!(template, "test", "template should be the same");

        Ok(())
    }
    #[test]
    fn test_build_prompt() -> Result<()> {
        let template_en = root_include_str!("prompt/en.md");
        let template_zh_cn = root_include_str!("prompt/zh-CN.md");
        let template_zh_hant = root_include_str!("prompt/zh-Hant.md");

        let summary = String::from("This is a test summary");

        let template_config = TemplateConfig::default();
        let builder = PromptBuilder::new(template_config);
        let prompt = builder.build(&summary).context("build should success")?;
        let target_prompt = template_en.replace("{CONTEXT}", &summary);
        assert_eq!(prompt, target_prompt, "prompt should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::English,
        });
        let builder = PromptBuilder::new(template_config);
        let prompt = builder.build(&summary).context("build should success")?;
        let target_prompt = template_en.replace("{CONTEXT}", &summary);
        assert_eq!(prompt, target_prompt, "prompt should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::SimplifiedChinese,
        });
        let builder = PromptBuilder::new(template_config);
        let prompt = builder.build(&summary).context("build should success")?;
        let target_prompt = template_zh_cn.replace("{CONTEXT}", &summary);
        assert_eq!(prompt, target_prompt, "prompt should be the same");

        let template_config = TemplateConfig::Default(DefaultTemplateConfig {
            language: Language::TraditionalChinese,
        });
        let builder = PromptBuilder::new(template_config);
        let prompt = builder.build(&summary).context("build should success")?;
        let target_prompt = template_zh_hant.replace("{CONTEXT}", &summary);
        assert_eq!(prompt, target_prompt, "prompt should be the same");

        Ok(())
    }
}
