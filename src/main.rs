use anyhow::Result;
use gai_rs::port::cli::App;

#[tokio::main]
async fn main() -> Result<()> {
    let app = App::default().parse()?;
    app.run().await?;
    Ok(())
}
