# Word Pass

## The puzzle

A seed string grows by copying letters: step N appends, reversed, the N letters starting at position N. Find a password far into the result; part two starts it 100 trillion letters later.

## The algorithm

**Never build the string.** After N steps the length is `seed + 1 + 2 + … + N`, a triangular number. For any position past the seed:

1. Binary-search for the step that wrote it.
2. Use the reverse-copy rule to find the earlier position it was copied from.
3. Repeat until the position lands inside the seed.

Each round shrinks the position to about the square root of its old value, so even 10¹⁴ resolves in a handful of rounds. This "trace it back" trick is worth remembering for any sequence defined by copying.

## The Rust

- **`u128` everywhere.** Positions and step counts reach around 10¹⁴, and squaring them for the length formula needs more than 64 bits.
- **Hand-written binary search.** `step_writing` doubles `high` until it overshoots, then narrows `low..high`.
- **Parsing labelled fields.** `find_map(|line| line.strip_prefix(label)?.strip_prefix(':'))` uses `?` *inside a closure* that returns `Option`, a compact way to try several steps.
- **Bytes vs chars.** `seed.as_bytes()[i] as char` is fine because the seed is ASCII. For arbitrary Unicode you'd need `chars()`.

## Code tour

`src/solutions/day08.rs`: `letter_at` is the heart of it. The test rebuilds the puzzle's 71-letter example one letter at a time.

## Try it yourself

1. Replace the hand-written binary search with `partition_point` on a range.
2. Build the string naively for small positions and write a test that compares it with `letter_at` for the first 10 000 letters.
