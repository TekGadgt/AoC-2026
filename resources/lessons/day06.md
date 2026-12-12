# Obscured Airfield

## The puzzle

A square grid of lights, given only as a list of which lights are wired together. Part one finds the middle light; part two places the whole grid on real coordinates using three anchor lights.

## The algorithm

**Coordinates from distances.** In a grid, the corners are the only lights with two neighbours. A breadth-first search from one corner, and from a neighbouring corner, gives every light two distances; those two numbers pin down its column and row.

**Matching an orientation.** The real grid might be rotated or mirrored, so the code tries all 8 symmetries of a square. For each, the first two anchors determine the spacing between lights and the offset, and the third anchor confirms or rejects the fit. The code insists that exactly one orientation fits.

## The Rust

- **Type aliases for readability.** `type Wiring = HashMap<u64, HashSet<u64>>;`
- **Sets prevent double counting.** A wire listed from both ends is inserted twice into a `HashSet`, but stored once, so corner detection stays correct.
- **The entry API with side effects.** BFS uses `distances.entry(next).or_insert_with(|| { queue.push_back(next); distance })` to record and enqueue in one step, only for new lights.
- **Constant tables.** The 8 orientations are a `const` array of 2×2 matrices.
- **`bool::then_some`.** `(placed == expected).then_some(placement)` turns a check into an `Option`.

## Code tour

`src/solutions/day06.rs`: `layout` builds coordinates, `Placement::fitting` tries one orientation, and `position` is the public entry point the test uses.

## Try it yourself

1. Remove the `HashSet` and use `Vec` neighbours instead. Which test or real input would break, and why?
2. Generalise `layout` to rectangular grids. What changes about finding corners?
