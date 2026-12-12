# Lava Flows

## The puzzle

Instructions that place named locations: fixed points, offsets from other locations, or midpoints between two. Part one follows them to the SHOVEL; part two finds `X`, a location that no instruction defines.

## The algorithm

**Rules work in both directions.** "B is +2,+3 from A" also means A is B minus (2,3). "M is between A and B" gives the third location from any two. Applying every rule repeatedly until nothing new is learned (a **fixpoint**) is enough for the SHOVEL.

**Linear algebra for the rest.** `X` sat in a rule whose other locations were also unknown, so only the rules *together* could place it. Each remaining rule became a linear equation (`2M − A − B = 0`, `B − A = (dx, dy)`), solved by **Gaussian elimination**. The arithmetic is done modulo the prime 2⁶¹ − 1 so it stays in exact integers. Division becomes multiplication by an inverse, computed with Fermat's little theorem: `a⁻¹ = a^(p−2) mod p`.

## The Rust

- **Lifetimes and zero-copy parsing.** `enum Rule<'a> { Offset(&'a str, Point, &'a str), … }` stores location names as slices of the original input instead of copying them into `String`s. The `'a` tells the compiler the rules can't outlive the input text.
- **`u128` for overflow-free multiplication.** Two 61-bit numbers multiply into up to 122 bits, so `multiply` widens to `u128` before taking the remainder.
- **`assert!` as a guardrail.** If two rules disagree about a location, or the equations contradict each other, the code stops instead of returning a wrong answer.

## A debugging story

The first attempt read "under a giant X" as a shape drawn by the points. Code probes that printed only counts showed the real structure: 188 names defined more than once, hundreds referenced but never defined, and `X` appearing in exactly one rule. A test written for the joint solver was also wrong at first: in it, `X` cancelled out of its own equations. The code correctly reported a contradiction.

## Code tour

`src/solutions/day07.rs`: `Rule::apply` propagates, `solve_jointly` builds and solves the equations, and `connected_to` keeps only the equations that matter for the target.

## Try it yourself

1. Write `inverse(a)` using the extended Euclidean algorithm instead of exponentiation, and check they agree.
2. When the equations leave `X` undetermined, report which other unknowns it depends on.
