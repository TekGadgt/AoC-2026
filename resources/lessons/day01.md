# Dusty Shed

## The puzzle

A list of container IDs, one per line. Part one multiplies the three most common IDs; part two multiplies the three least common.

## The algorithm

Count first, then rank. A single pass builds a tally of how often each ID appears, then sorting the tallies by count puts the answer at the front of the list. Both parts share the tally and differ only in sort order.

One subtlety: `HashMap` iterates in an unspecified order, so if two IDs tie, the "top three" could change between runs. Sorting by `(count, id)` instead of just `count` makes ties break the same way every time.

## The Rust

- **`HashMap` and the entry API.** `*tallies.entry(id).or_default() += 1` inserts a zero the first time an ID is seen, then increments it. No separate "does it exist?" check.
- **Parsing.** `id.parse()` returns a `Result`; `.expect("...")` turns a parse failure into a panic with a clear message. Rust infers the target type (`u64`) from how the value is used.
- **Sorting with keys.** `sort_by_key(|&(id, count)| (Reverse(count), id))` sorts by count descending, then ID ascending. `std::cmp::Reverse` flips the order of whatever it wraps.
- **Iterator chains.** `.iter().take(3).map(|&(id, _)| id).product()` reads left to right like a sentence.

## Code tour

`src/solutions/day01.rs` has two public functions, `part_one` and `part_two`, plus two private helpers: `tally` and `product_of_first_three`. The example from the puzzle lives in `tests/day01.rs`.

## Try it yourself

1. Change `product_of_first_three` to take the count as a parameter (`product_of_first(n)`).
2. Make `tally` return a `HashMap<u64, usize>` instead of a `Vec`, and move the `collect` into the callers. Which version reads better?
3. Add a check that fails loudly if the third and fourth most common IDs are tied.
