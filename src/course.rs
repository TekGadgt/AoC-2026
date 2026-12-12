use std::path::PathBuf;

use pulldown_cmark::{Options, Parser, html};

pub const DAYS: u8 = 12;

pub struct Lesson {
    pub title: String,
    pub html: String,
}

/// The course lesson for a day, written in Markdown under `resources/lessons`.
pub fn lesson(day: u8) -> Option<Lesson> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("resources/lessons/day{day:02}.md"));
    let markdown = std::fs::read_to_string(path).ok()?;

    let title = markdown
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map_or_else(|| format!("Day {day}"), str::to_owned);
    let body = markdown
        .lines()
        .skip_while(|line| !line.starts_with("# "))
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n");

    let mut rendered = String::new();
    html::push_html(&mut rendered, Parser::new_ext(&body, Options::ENABLE_TABLES));

    Some(Lesson { title, html: rendered })
}
