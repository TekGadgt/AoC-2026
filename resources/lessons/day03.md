# Foggy Forest

## The puzzle

A grid of trees. Count every set of four trees at the corners of a square: axis-aligned in part one, any rotation in part two.

## The algorithm

Pick two trees and treat them as one side of a square. Rotating that side 90° tells you exactly where the other two corners must be:

```text
side vector (dx, dy)  →  rotated (-dy, dx)
```

If trees are at both of those positions, it's a square. The trap is counting each square four times (once per side). The fix is to only measure from one **canonical** side: the one pointing right and not upward (`dx > 0, dy >= 0`). Every square has exactly one such side.

## The Rust

- **Tuples as coordinates.** `type Tree = (i64, i64);` gives a readable name to a plain tuple.
- **Signed integers.** Coordinates are `i64`, because a rotated corner can land at a negative position. With `usize`, that would panic in debug builds instead of simply not being found.
- **`HashSet` lookups.** `trees.contains(&(x, y))` answers "is there a tree here?" in constant time.
- **`flat_map` and `move` closures.** Pairing every tree with every other tree is `trees.iter().flat_map(|&a| trees.iter().map(move |&b| (a, b)))`. The inner closure needs `move` so it owns its copy of `a`.

## Code tour

`src/solutions/day03.rs`: `trees` parses the grid into a set, and `is_square` does the rotation check. Part one is part two with an extra filter for horizontal sides.

## Try it yourself

1. Part one only needs pairs of trees in the same row, but the loop still visits every pair, which is O(n²). Group trees by row first and measure the difference.
2. Write a test for a map with one rotated square and nothing else.
