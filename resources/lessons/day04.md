# Perilous Pier

## The puzzle

Damaged barcodes, with `?` for unreadable colours. A printer repeats a short instruction list to fill the barcode. Find the shortest list that matches every known colour; part two joins every line into one giant barcode.

## The algorithm

A program of length `p` prints position `i` with instruction `i mod p`. So length `p` works exactly when, for each remainder class, all the known colours agree. Try `p = 1, 2, 3, …` and stop at the first one that works; `p = n` always does.

## The Rust

- **`Option<char>` per slot.** `vec![None; length]` holds "not decided yet" for each instruction.
- **`get_or_insert`.** `*slot.get_or_insert(color) == color` either fills an empty slot or checks the existing value, in one expression.
- **Short-circuiting.** `.all(...)` stops at the first conflict, so failing lengths are rejected quickly.
- **Ranges as iterators.** `(1..len).find(|&p| repeats_every(&colors, p))` searches lengths lazily.

## Code tour

`src/solutions/day04.rs`: `shortest_program` tries lengths; `repeats_every` checks one length. Part two is three lines: join, then reuse.

## Try it yourself

1. Return the actual shortest program, not just its length. What should a `?`-only slot print?
2. The search is O(n²) in the worst case. Look up the *prefix function* used for string periods, and think about why wildcards make it harder.
