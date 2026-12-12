# Advent of Code 2026 in Laravel for Rust

A Laravel for Rust application for solving Advent of Code 2026. Puzzles are solved through console commands; puzzle inputs and known answers live in a SQLite database at `storage/app/database.sqlite`. A local Inertia + React site shows each day's answers, input, and a course lesson.

## Project Layout

- `src/solutions/` — One module per day (`day01.rs`, ...), each exposing `pub fn part_one(input: &str) -> impl Display` and `pub fn part_two(input: &str) -> impl Display`. Register a day in the `days!` list in `src/solutions/mod.rs` (e.g. `days! { 1 => day01, 2 => day02 }`).
- `src/console/` — Console commands: `puzzle:fetch` (`fetch.rs`), `solve` (`solve.rs`), `puzzle:answers` (`answers.rs`), and `site:export` (`export.rs`).
- `src/models/puzzle.rs` — The `Puzzle` model: a day's input plus its confirmed `part_one`/`part_two` answers.
- `src/config/` — The SQLite connection (`database.rs`); in `services.rs`, the `AdventOfCode` section (`AOC_SESSION`, `AOC_USER_AGENT`) and the `Site` section (`AOC_SHOW_INPUTS`, default true).
- `src/site.rs` — `Day`, everything the site shows about a day except its input; shared by the handlers and `site:export`.
- `src/routes/web.rs`, `src/http/handlers/days.rs` — The site: `/` lists days, `/days/{day}` renders one day (404 outside the registered range).
- `src/course.rs`, `resources/lessons/dayNN.md` — Per-day course lessons, Markdown rendered with pulldown-cmark; the first `# ` line is the title. Bump `course::DAYS` when adding a day.
- `resources/js/` — React pages (`pages/Days/Index.tsx`, `pages/Days/Show.tsx`) and components for the local site.
- `site/` — The public static site: a separate Astro project that reads `export/days.json` and builds into `docs/` for GitHub Pages. It has its own `package.json`; root frontend tooling ignores `site/` and `docs/`.
- `database/migrations/` — Schema migrations.
- `tests/` — `puzzles.rs` covers the commands, `site.rs` the web pages; add a `dayNN.rs` per day testing `part_one`/`part_two` against the puzzle's worked example.

## Commands

- Migrate the database: `laravel migrate`
- Store an input: `laravel puzzle:fetch 1` (downloads using `AOC_SESSION`), or `laravel puzzle:fetch 1 --file path/to/input.txt`; `--force` replaces a stored input
- Solve a day: `laravel solve 1`; `laravel solve 1 --save` records the answers as correct so later runs report whether they still match
- List saved answers: `laravel puzzle:answers` (reads the database; runs no solvers)
- Export the site's data: `laravel site:export` writes `export/days.json` (answers, lesson HTML, input stats; never inputs) for a static build; `--output` changes the path
- Build the static site: `cd site && npm run build` (runs `astro check`, writes `docs/`); commit `export/days.json` and `docs/` together
- Run tests: `cargo test` (filter by name, e.g. `cargo test day01`); tests use an in-memory SQLite database
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Run the site: `npm run dev` (server + Vite), or `npm run build` then `laravel serve`
- Check the frontend: `npm run types:check`, `npm run check` (`npm run check:fix` to format)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Keep each day's solution a pure function of its input string; database and network access belong in console commands.
- Never commit puzzle inputs or paste them into tests: Advent of Code asks that inputs not be redistributed. Tests use the examples from the puzzle text. The site is local-only; never send the input in page props when `AOC_SHOW_INPUTS` is false (see the README's public-deploy checklist).
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection. Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, and Rust style.
- `database-and-models` — Models, typed queries, forward-only migrations, schema builder, and factories.
- `testing-laravel-rust-apps` — Writing tests, database setup, and faking subsystems.
- `queues-and-workflows` — Queued jobs, events, listeners, and scheduled tasks.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
