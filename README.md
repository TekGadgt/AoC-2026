# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026), written as a [Laravel for Rust](https://laravel.com/rust) console application.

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
cargo test                      # run the tests
```

Each day lives in `src/solutions/dayNN.rs` and is registered in `src/solutions/mod.rs`.
