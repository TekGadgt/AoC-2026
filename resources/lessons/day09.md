# Peaceful Parlor

## The puzzle

A grid of circuit traces (`|-F7LJ`), with damaged tiles (`.`) and obstructions (`#`). Part one deduces whatever tiles are forced; part two finds the one way to make every trace part of a single closed loop.

## The algorithm

**Constraint propagation.** Each tile keeps a set of possible shapes. A shape is crossed off if it would connect toward an edge or obstruction, or toward a neighbour that can't connect back. Repeat until nothing changes, and any tile down to one shape is deduced.

**Backtracking for part two.** Now every link between neighbours is on, off or unknown. Rules: each tile has exactly two links on. To stop small loops forming too early, the code tracks the two ends of every partial path (`partner`) and never joins a path's ends until it covers every tile. When the rules stall, it guesses at the path end with the fewest options and undoes guesses that hit a contradiction. This is a Hamiltonian cycle search, which is hard in general but fast when the rules do most of the work.

## The Rust

- **Bit sets.** Six possible shapes fit in a `u8`. `candidates & (1 << shape)` tests one shape, and `count_ones() == 1` asks "is it decided?".
- **`#[derive(Clone)]` for snapshots.** Each guess clones the whole `Circuit`. That's simpler than undoing changes, and fast enough here.
- **An explicit stack.** Guesses live in a `Vec<Circuit>` instead of recursive calls, so a deep search can't overflow the call stack.
- **Let-chains (Rust 2024).** `if degree == 1 && … && let Some(&(wire, _)) = …` combines conditions and pattern matching in one `if`.

## Code tour

`src/solutions/day09.rs`: `Board` handles part one; `Circuit::connect`, `Circuit::settle` and `Circuit::search` handle part two.

## Try it yourself

1. Count how many guesses the search makes on the examples, then on your input.
2. Check whether the loop is unique: keep searching after the first solution and see if a second one appears.
