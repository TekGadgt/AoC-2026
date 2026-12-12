# Fulminating Farmland

## The puzzle

A robot walks along a repeating ribbon of six colours (`roygbv…`). Each instruction names the next colour to walk to. Part one totals the distance; part two rearranges the instructions so every move is as long as possible.

## The algorithm

Turn colours into positions 0–5 and the ribbon becomes modular arithmetic: the distance from colour `p` to the next `t` is `(t - p - 1) mod 6 + 1`, which gives 6 (a full loop) when `t == p`.

Part two is a **greedy** algorithm: count how many of each colour remain, and at every step take the colour that sends the robot furthest. Greedy works here because choosing the longest move never makes a later move shorter than it would otherwise be.

## The Rust

- **`const` values.** `const WAYPOINTS: &str = "roygbv";` and `const COLORS: usize = WAYPOINTS.len();` are evaluated at compile time.
- **Unsigned arithmetic.** `usize` can't go negative, so `(target + COLORS - position - 1) % COLORS` adds `COLORS` first to avoid underflow. In a debug build, subtracting below zero panics.
- **`impl Iterator` return types.** `fn program(input: &str) -> impl Iterator<Item = usize> + '_` returns a lazy iterator without naming its long, complicated type. The `'_` says the iterator borrows from `input`.
- **`while let`.** `while let Some(target) = furthest_available(...)` loops until the helper returns `None`.

## Code tour

`src/solutions/day02.rs`: `program` parses, `step` measures one move, `furthest_available` picks the greedy choice. Both parts reuse `program` and `step`.

## Try it yourself

1. Part two currently picks one instruction at a time. If the robot is at orange and has 40 `o` instructions left, it can take all of them at once (each is distance 6). Rewrite the loop to batch repeated colours.
2. Replace the `expect` in `program` with a `Result` that reports the bad character and its position.
