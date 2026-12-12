# Unfathomable Workshop

## The puzzle

Rooms that recursively contain rooms. After eight expansions the map is about 6 × 10¹² tiles across. Find the shortest path from the left edge to the right edge.

## The algorithm

**Find the self-similarity, then compress.** Probes on the real input showed:

- every room has one doorway per side, always at the middle, so neighbouring doorways line up; and
- every block of rooms, at every scale, only connects through the middle doorway of each side.

So any block, however large, behaves like a single room with four doorways. It can be reduced to a 4×4 table of distances between them. Each level is then a small Dijkstra over a 19×19 grid of the previous level's tables, and nine levels finish in under a second, without ever building the map.

**Trust, but verify.** The whole method depends on that middle-doorway property, so the code checks it at every level and stops with an error if any other edge doorway connects anywhere.

## The Rust

- **Dijkstra with `BinaryHeap<Reverse<…>>`** and lazy deletion: instead of updating entries inside the heap, it pushes duplicates and skips stale ones with `if steps[node].is_some_and(|known| taken > known) { continue; }`.
- **Fixed-size arrays as small matrices.** `type Doorways = [[Option<u64>; 4]; 4];` keeps each block's summary on the stack.
- **Indexing nodes.** `(row * size + column) * 4 + door` flattens a 3-D index into one `usize` for a `Vec` graph.
- **Iterating with `enumerate`.** Clippy flagged `for to in 0..4` used to index an array; the fix was `for (to, steps) in row.iter().enumerate()`.

## Code tour

`src/solutions/day12.rs`: `mundane_doorways` measures inside one room, `block_doorways` builds one level, and `fewest_steps` stacks the levels.

## Try it yourself

1. Remove the middle-doorway assertion and build an example where the shortcut gives a wrong answer.
2. Print how the West-to-East distance grows at each level. Is the growth factor roughly constant?
