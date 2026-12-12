use std::path::PathBuf;

use laravel::console::{Console, command};
use serde::Serialize;

use crate::site::Day;

#[derive(Serialize)]
struct Export {
    year: u16,
    days: Vec<Day>,
}

/// Write every day's answers and lesson to JSON for a static site. Puzzle inputs are never included.
#[command("site:export")]
pub async fn export(
    /// Where to write the JSON.
    #[arg(long, default_value = "export/days.json")]
    output: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    let export = Export {
        year: 2026,
        days: Day::all().await?,
    };
    let json = serde_json::to_string_pretty(&export)?;

    if let Some(directory) = output.parent() {
        tokio::fs::create_dir_all(directory).await?;
    }
    tokio::fs::write(&output, json + "\n").await?;

    console.info(format!("Exported {} days to {}.", export.days.len(), output.display()));

    Ok(())
}
