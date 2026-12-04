use std::path::PathBuf;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;
use laravel::model::create;

use crate::config::services::AdventOfCode;
use crate::models::Puzzle;

/// Store a day's puzzle input, downloading it from adventofcode.com unless a file is given.
#[command("puzzle:fetch")]
pub async fn fetch(
    /// The puzzle's day.
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
    /// Read the input from this file instead of downloading it.
    #[arg(long)]
    file: Option<PathBuf>,
    /// Replace an input that's already stored.
    #[arg(long)]
    force: bool,
    advent: Section<AdventOfCode>,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !force && Puzzle::first_where(Puzzle::day.eq(day)).await?.is_some() {
        console.info(format!(
            "Day {day}'s input is already stored. Pass --force to replace it."
        ));

        return Ok(0);
    }

    let input = match file {
        Some(path) => tokio::fs::read_to_string(path).await?,
        None => match download(day, &advent).await? {
            Some(input) => input,
            None => {
                console.error("Set AOC_SESSION in .env to download inputs, or pass --file.");

                return Ok(1);
            }
        },
    };

    Puzzle::update_or_create(Puzzle::day.eq(day), create!(Puzzle { input, .. })).await?;

    console.success(format!("Stored day {day}'s input."));

    Ok(0)
}

async fn download(day: u8, advent: &AdventOfCode) -> laravel::Result<Option<String>> {
    let Some(session) = &advent.session else {
        return Ok(None);
    };

    let response = client::get(format!("https://adventofcode.com/2026/day/{day}/input"))
        .header("cookie", format!("session={session}"))
        .header("user-agent", &advent.user_agent)
        .ensure_successful()
        .await?;

    Ok(Some(response.text().into_owned()))
}
