use std::{fmt::Display, str::FromStr};

use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
pub enum Language {
    #[serde(rename = "en")]
    #[default]
    English,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
    #[serde(rename = "zh-Hant")]
    TraditionalChinese,
}

impl Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::English => write!(f, "en"),
            Self::SimplifiedChinese => write!(f, "zh-CN"),
            Self::TraditionalChinese => write!(f, "zh-Hant"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("unsupported language {0}")]
    Unsupported(String),
}

impl FromStr for Language {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.to_ascii_lowercase();
        let s = s.split('-').collect::<Vec<_>>();
        let primary_language = s.first();
        match primary_language {
            Some(&"en") => Ok(Self::English),
            Some(&"zh") => match s.get(1) {
                Some(&"hk") | Some(&"tw") | Some(&"hant") => Ok(Self::TraditionalChinese),
                _ => Ok(Self::SimplifiedChinese),
            },
            _ => Err(ParseError::Unsupported(s.join("-"))),
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use anyhow::{Context, Result};

    use super::*;

    #[test]
    fn test_language_display() -> Result<()> {
        assert_eq!(
            Language::English.to_string(),
            "en",
            "Language::English display should be 'en'"
        );
        assert_eq!(
            Language::SimplifiedChinese.to_string(),
            "zh-CN",
            "Language::SimplifiedChinese display should be 'zh-CN'"
        );
        assert_eq!(
            Language::TraditionalChinese.to_string(),
            "zh-Hant",
            "Language::TraditionalChinese display should be 'zh-Hant'"
        );
        Ok(())
    }
    #[test]
    fn test_language_parse() -> Result<()> {
        // Test english language parsing
        let language = "en".parse::<Language>().context("parse should succes")?;
        assert_eq!(
            language,
            Language::English,
            "Language::English should be parsed correctly"
        );
        let language = "en-US".parse::<Language>().context("parse should succes")?;
        assert_eq!(
            language,
            Language::English,
            "Language::English should be parsed correctly"
        );

        // Test simplified chinese language parsing
        let language = "zh".parse::<Language>().context("parse should success")?;
        assert_eq!(
            language,
            Language::SimplifiedChinese,
            "Language::SimplifiedChinese should be parsed correctly"
        );
        let language = "zh-CN"
            .parse::<Language>()
            .context("parse should success")?;
        assert_eq!(
            language,
            Language::SimplifiedChinese,
            "Language::SimplifiedChinese should be parsed correctly"
        );
        // zh with unknown postfix should default to SimplifiedChinese
        let language = "zh-XX"
            .parse::<Language>()
            .context("parse should success")?;
        assert_eq!(
            language,
            Language::SimplifiedChinese,
            "Language::SimplifiedChinese should be parsed correctly"
        );

        // Test traditional chinese language parsing
        let language = "zh-Hant"
            .parse::<Language>()
            .context("parse should success")?;
        assert_eq!(
            language,
            Language::TraditionalChinese,
            "Language::TraditionalChinese should be parsed correctly"
        );
        let language = "zh-hk"
            .parse::<Language>()
            .context("parse should success")?;
        assert_eq!(
            language,
            Language::TraditionalChinese,
            "Language::TraditionalChinese should be parsed correctly"
        );
        let language = "zh-tw"
            .parse::<Language>()
            .context("parse should success")?;
        assert_eq!(
            language,
            Language::TraditionalChinese,
            "Language::TraditionalChinese should be parsed correctly"
        );

        // Test unsupported language parsing
        let err = "invalid"
            .parse::<Language>()
            .err()
            .context("parse should fail")?;
        assert!(matches!(err, ParseError::Unsupported(_)));

        Ok(())
    }
}
