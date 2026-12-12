use serde::Serialize;

use crate::course::{self, DAYS};
use crate::models::Puzzle;
use crate::solutions;

/// Everything the site shows about a day, apart from its input.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub day: u8,
    pub title: String,
    pub lesson_html: Option<String>,
    pub parts_solved: usize,
    pub part_one: Option<String>,
    pub part_two: Option<String>,
    pub input_stats: Option<InputStats>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputStats {
    pub lines: usize,
    pub characters: usize,
}

impl Day {
    pub fn new(day: u8, puzzle: Option<&Puzzle>) -> Self {
        let lesson = course::lesson(day);

        Self {
            day,
            title: lesson
                .as_ref()
                .map_or_else(|| format!("Day {day}"), |lesson| lesson.title.clone()),
            lesson_html: lesson.map(|lesson| lesson.html),
            parts_solved: solutions::find(day).map_or(0, |parts| parts.len()),
            part_one: puzzle.and_then(|puzzle| puzzle.part_one.clone()),
            part_two: puzzle.and_then(|puzzle| puzzle.part_two.clone()),
            input_stats: puzzle.map(|puzzle| InputStats {
                lines: puzzle.input.lines().count(),
                characters: puzzle.input.chars().count(),
            }),
        }
    }

    /// Every day in the course, solved or not.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let puzzles = Puzzle::query().order_by(Puzzle::day).get().await?;

        Ok((1..=DAYS)
            .map(|day| Self::new(day, puzzles.iter().find(|puzzle| puzzle.day == day)))
            .collect())
    }
}
