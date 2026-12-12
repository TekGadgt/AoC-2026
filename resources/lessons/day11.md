# Sprawling Warehouse

## The puzzle

An assembly program with one register and conditional instructions. Part one runs it on 2026; part two counts every input that produces 2026, which turns out to be hundreds of trillions.

## The algorithm

**Run the program backwards on sets.** Every instruction can be undone: `acc + X` by subtracting X, and `X − acc` undoes itself. Start from the set `{2026}` and walk the program from bottom to top. For each instruction, the earlier values are:

- the undone operation applied to the current set, limited to values where the condition held, plus
- the current set unchanged, limited to values where the condition failed.

Keeping the set as merged integer ranges makes the final count a sum of range lengths. This is a small taste of **abstract interpretation**: running a program on sets of values instead of single values.

## The Rust

- **`fold` over a reversed iterator.** `program.iter().rev().fold(vec![(item, item)], |after, instruction| instruction.undo(&after))` is the whole backwards pass.
- **Ranges as tuples.** `(i128, i128)` inclusive ranges, with `i128::MIN` and `i128::MAX` standing in for "unbounded". They're only ever compared, never added to, so they can't overflow.
- **Sort and merge.** `merged` sorts ranges with `sort_unstable` and joins overlapping or touching ones in a single pass.

## Code tour

`src/solutions/day11.rs`: `Instruction::undo`, `Condition::split`, `overlap` and `merged`. The test checks all 40 IDs the puzzle lists, not just their count.

## Try it yourself

1. Add an `acc = acc * X` instruction. Why is undoing it harder, and what does that do to the range representation?
2. Write a brute-force check for the example over −10 000..10 000 and compare it with `locations_of`.
