use std::time::Duration;

use gai_rs::port::cli::Spinner;

#[test]
fn test_spinner() {
    let spinner = Spinner::new("test");
    spinner.start();
    std::thread::sleep(Duration::from_secs(1));
    spinner.finish();
}
