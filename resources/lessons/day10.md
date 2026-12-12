# Icy Expanse

## The puzzle

Maze regions with robots and shelters. Part one moves robots one at a time and minimises the total moves; part two broadcasts every move to all robots at once.

## The algorithm

**Part one: the assignment problem.** Breadth-first search gives every robot's distance to every shelter. Then each robot needs its own shelter, with the smallest total distance. Trying every pairing is n! work. The **Hungarian algorithm** does it in O(n³): it keeps a "price" on every robot and shelter so that no adjusted cost goes negative, then adds robots one at a time along the cheapest chain of reassignments.

**Part two: A\* search.** The state is every robot's position at once, and one broadcast moves them all. Plain breadth-first search over that space didn't finish in two minutes. Three fixes brought it under a second:

1. Pack all positions into one `u128`, so states are cheap to hash.
2. Merge robots in identical areas with identical starts: they always move in lockstep.
3. Use A*: each broadcast moves a robot at most one tile, so the furthest robot's walk to a shelter is a lower bound that never overestimates.

## The Rust

- **`BinaryHeap` + `Reverse`.** Rust's heap is a max-heap. Wrapping entries in `std::cmp::Reverse` turns it into the min-heap A* needs.
- **Bit packing.** `(packed << width) | position as u128` builds the state, with masks and shifts to unpack it.
- **`#[derive(PartialEq)]`.** Comparing whole `Area` structs is what makes merging identical robots a one-liner: `if !robots.contains(&area)`.
- **Measure before optimising.** Throwaway probe tests printed only sizes and timings per region, which showed exactly which region was slow.

## Code tour

`src/solutions/day10.rs`: `cheapest_assignment` is the Hungarian algorithm; `fewest_broadcasts` is the A* search; `Area::around` maps a robot's reachable tiles.

## Try it yourself

1. Replace `cheapest_assignment` with brute force over permutations, and check it agrees on the examples.
2. Count how many states A* expands compared with plain breadth-first search on the third example.
