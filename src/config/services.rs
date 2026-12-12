use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct AdventOfCode {
    /// The `session` cookie from a logged-in adventofcode.com browser session.
    #[env("AOC_SESSION")]
    pub session: Option<String>,

    /// Advent of Code asks automated tools to identify themselves with contact details.
    #[env("AOC_USER_AGENT", default = "AoC-2026 Laravel for Rust solver")]
    pub user_agent: String,
}

#[derive(Debug, Clone, Section)]
pub struct Site {
    /// Puzzle inputs must stay private, so set this to false before serving the site anywhere public.
    #[env("AOC_SHOW_INPUTS", default = true)]
    pub show_inputs: bool,
}
