use laravel::console::{Console, command};

use crate::models::Puzzle;

/// List every day's saved answers.
#[command("puzzle:answers")]
pub async fn answers(console: &mut Console) -> laravel::Result<()> {
    let puzzles = Puzzle::query().order_by(Puzzle::day).get().await?;

    if puzzles.is_empty() {
        console.info("No puzzles are stored yet. Run `laravel puzzle:fetch <day>`.");

        return Ok(());
    }

    let unsaved = String::from("-");
    console.table(
        ["Day", "Part 1", "Part 2"],
        puzzles.iter().map(|puzzle| {
            [
                puzzle.day.to_string(),
                puzzle.part_one.clone().unwrap_or_else(|| unsaved.clone()),
                puzzle.part_two.clone().unwrap_or_else(|| unsaved.clone()),
            ]
        }),
    );

    Ok(())
}
