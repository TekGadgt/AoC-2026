# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026), written as a [Laravel for Rust](https://laravel.com/rust) application, with a lesson per day on the algorithm and the Rust behind it. Browse them at [tekgadgt.github.io/AoC-2026](https://tekgadgt.github.io/AoC-2026/).

## Setup

```shell
cp .env.example .env
laravel key:generate
laravel migrate
```

To download inputs, set `AOC_SESSION` in `.env` to the `session` cookie from a logged-in adventofcode.com browser, and set `AOC_USER_AGENT` to something that identifies you.

## Usage

```shell
laravel puzzle:fetch 1          # store day 1's input (or pass --file input.txt)
laravel solve 1                 # print both parts' answers
laravel solve 1 --save          # record them as correct for later runs
laravel puzzle:answers          # list every saved answer
laravel site:export             # write export/days.json for a static site
cargo test                      # run the tests
```

Each day lives in `src/solutions/dayNN.rs` and is registered in `src/solutions/mod.rs`.

## Website

A small Inertia + React site lists every day with its saved answers and input, plus a lesson per day that walks through the solution's algorithm and the Rust behind it. Lessons are Markdown in `resources/lessons/dayNN.md`.

```shell
npm ci
npm run dev                     # Rust server + Vite with hot reload
# or
npm run build && laravel serve  # built assets
```

### Static site (GitHub Pages)

The public version is an Astro site in `site/` that builds from a JSON export instead of the database, into `docs/`:

```shell
laravel site:export                   # write export/days.json from the database
cd site && npm ci && npm run build    # build the static site into docs/
```

`export/days.json` holds each day's title, saved answers, lesson HTML and input size, but never the input itself. Commit it and `docs/` together; CI fails if `docs/` doesn't match a fresh build. Re-run both steps after `laravel solve N --save` or a lesson edit. `cd site && npm run dev` serves it locally with hot reload.

GitHub Pages serves it from **Settings → Pages → Deploy from a branch**, branch `main`, folder `/docs`, at https://tekgadgt.github.io/AoC-2026/. `site/astro.config.mjs` sets that URL's `/AoC-2026` base path; change `site` and `base` there if the repository or domain changes.

## Keeping inputs private

Advent of Code asks that puzzle inputs not be redistributed. The site is meant to run locally, where showing your own inputs is fine. Before serving it anywhere public:

1. Set `AOC_SHOW_INPUTS=false`. Day pages then show only line and character counts, never the input text.
2. Deploy a database that holds no inputs. `storage/app/database.sqlite` contains every input you fetched, so don't ship it; seed the public database with answers only, or blank the `input` column first.
3. Keep `dataset_text_files/` out of the deploy (it's already in `.gitignore`).
4. Check a day page's HTML source too: Inertia embeds page props in it, so anything a handler sends is public even if the page doesn't display it. The spoiler toggle only hides answers on screen; it doesn't make anything private.
