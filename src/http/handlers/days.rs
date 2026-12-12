use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::Site;
use crate::course::DAYS;
use crate::models::Puzzle;
use crate::site::Day;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DaySummary {
    day: u8,
    title: String,
    parts_solved: usize,
    part_one: Option<String>,
    part_two: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let days: Vec<DaySummary> = Day::all()
        .await?
        .into_iter()
        .map(|day| DaySummary {
            day: day.day,
            title: day.title,
            parts_solved: day.parts_solved,
            part_one: day.part_one,
            part_two: day.part_two,
        })
        .collect();

    Ok(inertia::render("Days/Index", props! { days }))
}

pub async fn show(Params(day): Params<u8>, site: Section<Site>) -> laravel::Result<Page> {
    if !(1..=DAYS).contains(&day) {
        return Err(laravel::abort(404));
    }

    let puzzle = Puzzle::first_where(Puzzle::day.eq(day)).await?;
    let page = Day::new(day, puzzle.as_ref());

    Ok(inertia::render(
        "Days/Show",
        props! {
            day,
            title => page.title,
            lessonHtml => page.lesson_html,
            partsSolved => page.parts_solved,
            partOne => page.part_one,
            partTwo => page.part_two,
            inputStats => page.input_stats,
            input => if site.show_inputs { puzzle.map(|puzzle| puzzle.input) } else { None },
            inputsHidden => !site.show_inputs,
            previous => (day > 1).then(|| day - 1),
            next => (day < DAYS).then(|| day + 1),
        },
    ))
}
