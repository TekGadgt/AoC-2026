use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::Puzzle;
use crate::solutions;

/// Solve a day's puzzle against its stored input.
#[command("solve")]
pub async fn solve(
    /// The puzzle's day.
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
    /// Record these answers as correct, to check future runs against.
    #[arg(long)]
    save: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(parts) = solutions::find(day) else {
        console.error(format!(
            "Day {day} has no solution yet. Register it in src/solutions/mod.rs."
        ));

        return Ok(1);
    };

    let Some(mut puzzle) = Puzzle::first_where(Puzzle::day.eq(day)).await? else {
        console.error(format!("Day {day} has no input yet. Run `laravel puzzle:fetch {day}`."));

        return Ok(1);
    };

    let answers: Vec<String> = parts.iter().map(|part| part(&puzzle.input)).collect();
    let known = [&puzzle.part_one, &puzzle.part_two];

    console.table(
        ["Part", "Answer", "Known answer"],
        answers.iter().zip(known).enumerate().map(|(index, (answer, known))| {
            [
                (index + 1).to_string(),
                answer.clone(),
                verdict(answer, known).to_owned(),
            ]
        }),
    );

    if save {
        let mut answers = answers.into_iter();
        let part_one = answers.next().or(puzzle.part_one.clone());
        let part_two = answers.next().or(puzzle.part_two.clone());

        update!(puzzle { part_one, part_two }).await?;

        console.success(format!("Saved day {day}'s answers."));
    }

    Ok(0)
}

fn verdict(answer: &str, known: &Option<String>) -> &'static str {
    match known {
        None => "unknown",
        Some(known) if known == answer => "matches",
        Some(_) => "differs",
    }
}
