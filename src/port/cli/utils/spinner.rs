use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

pub struct Spinner {
    inner: ProgressBar,
    finish_style: ProgressStyle,
}

impl Spinner {
    pub fn new(message: &str) -> Self {
        let spinner = ProgressBar::new_spinner();
        let style = ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
            .template(Self::template())
            .unwrap();
        spinner.set_style(style);
        spinner.set_message(String::from(message));

        let finish_style = ProgressStyle::default_spinner()
            .tick_chars("✔✔")
            .template(Self::template())
            .unwrap();

        Self {
            inner: spinner,
            finish_style,
        }
    }

    pub fn start(&self) {
        self.inner.enable_steady_tick(Duration::from_millis(100));
    }

    pub fn finish(&self) {
        self.inner.set_style(self.finish_style.clone());
        self.inner.tick();
        self.inner.finish();
    }

    fn template() -> &'static str {
        "{spinner:.green} {elapsed:.dim} {msg}"
    }
}
