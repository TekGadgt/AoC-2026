# Rhythmic Factory

## The puzzle

A microwave with strange buttons: append digits, multiply, divide, replace digits, convert to octal, backspace. Part one sums every number reachable in three presses; part two drops the press limit but caps the display at four digits.

## The algorithm

**Breadth-first search over states.** The state is just the displayed number. Start from `{0}`, press every button on every number in the frontier, and keep the new values. Part one stops after three rounds; part two runs until a round finds nothing new. The four-digit cap is what makes part two finite.

## The Rust

- **Enums with data.** `Button` has variants like `Multiply(u128)` and `Replace(String, String)`. Each button's behaviour lives in one `match` inside `press`.
- **Returning `Option` for "can't".** `press` returns `Option<u128>`: `checked_mul` and `checked_div` give `None` on overflow or division by zero, instead of panicking or wrapping.
- **Generic closures.** `explore` takes `press: impl Fn(&Button, u128) -> Option<u128>`, so each part passes in its own rule (panic on overflow vs. ignore anything over 9999).
- **A real borrow-checker error.** The first version failed with E0373: a closure returned from `flat_map` borrowed a local variable that died at the end of the outer closure. The fix was `move` (so the inner closure owns its copy) plus `let press = &press;` (so what gets moved is a cheap reference).

## Code tour

`src/solutions/day05.rs`: `Button::parse`, `Button::press` and the shared `explore` search.

## Try it yourself

1. Add a `[neg]` button that flips the sign. What has to change about the types?
2. Make `explore` return the number of presses needed to reach each value.
