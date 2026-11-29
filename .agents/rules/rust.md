---
paths:
  - "wasm/**/*.rs"
---

# Rust coding conventions

Applies to the Rust in `wasm/`. Formatting is left to rustfmt (`wasm/rustfmt.toml`), and conventions a machine can check to clippy (`[lints]` in `wasm/Cargo.toml`, ones that apply only to the game itself at the top of `wasm/src/lib.rs`, exceptions for tests in `wasm/clippy.toml`); keep `pnpm fmt` and `pnpm lint` passing. This file records the judgments a machine can't check. "Subtract before you add" and "Comments" in AGENTS.md also apply as they are.

## Names

- Types and enum variants are `UpperCamelCase`; functions, variables, and modules are `snake_case`; constants are `SCREAMING_SNAKE_CASE` ([naming in the Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html))
- Constants and fields for numbers with units put the unit in the name (`GO_FRAMES`, `CAMERA_LEAD_AT_FULL_SPEED`, `_S` for seconds, `_PX` for pixels). Coordinates default to world pixels with y pointing down, and time defaults to frame counts. Say so in the name only when it differs
- Functions returning a boolean start with `is_` / `has_` / `can_`, or have a name that reads as a predicate (`overlaps_interior`, `contains`)
- Don't invent abbreviations. Words established in the game (`vx`, `vy`, `hud`, `sfx`) are fine
- Test names state, as a sentence, what holds (`a_longer_run_up_jumps_higher`)

## Types and state

- Represent state with an enum. Don't line up `bool`s that can't be true at the same time. Keep per-state progress in the variant's associated values (`State::Roll(u16)`)
- If the differences between kinds are only values, don't scatter `match` arms; gather them in one place, an enum method or a table (a `const` array)
- In a `match` whose arms behave differently, don't lump enum variants into `_ =>`. Let the compiler tell you what to fix when a variant is added. `_ => None` or `matches!` that picks out a single variant is fine
- Don't keep in a field what can be derived from other values. Derive it with a function each time
- Give small value types `#[derive(Clone, Copy, Debug, PartialEq)]` and pass them by value. Add `Eq`, `Default`, and `Hash` when you use them
- When a raw number or tuple (`(f32, f32)`) starts being used with the same meaning in two or more places, make it a named type (`Rect`, `Edges`, `LeftRight<T>`)
- Use `as` numeric conversions only where the range is obvious (screen size, table indices). Values that can be negative or out of range go through `clamp` or `try_from`

## Functions and modules

- A function does one thing. When the same group of arguments starts traveling through many functions, or a `bool` argument starts switching behavior, gather them into a type or enum
- Make calculations pure functions that take `&self` or values and return values, and gather state mutation into the `step` family on `Game` and `Player`
- Visibility only as much as needed. Don't put `pub` on things other modules don't use
- Confine the `wasm_bindgen` boundary to `lib.rs`, and keep other modules plain Rust that knows nothing of wasm. Names passed to JS are lowerCamelCase via `js_name`
- Small constructor functions that can be `const fn` are made `const fn`, so tables can be written as `const`

## File layout

Arrange it so that reading from the top tells you, in order, what the file is, what can be tuned, and how processing flows.

- From the top: `use`, constants and `static`s, types and their `impl`s, functions not belonging to a type, `#[cfg(test)] mod tests`
- Put a type's definition before its `impl`. Don't write `impl Foo` above `struct Foo` or `enum Foo`
- Keep a type's definitions together. Don't put other type definitions between `enum Foo` → `impl Foo` → `impl Trait for Foo`
- Put the file's main type first (`Game` in `game.rs`), and the component types it uses after
- Order functions by visibility, then by call order. `pub` first, private after, and within the same visibility put callers before callees. Methods inside an `impl` are the same, except that associated functions that don't take `self` (constructors like `new`) go at the top of the `impl`
- If you are unsure how to order things, don't force it; question whether the function belongs to this file's concern. If the concern is different, splitting it into another module removes the doubt about ordering along with it
- Constants used by several functions, and numbers that tune the feel (speeds, frame counts, colors), are gathered at the top of the file. Numbers that tune the feel go at the top even if only one function uses them. Constants that aren't tuning targets and only mean something inside one function (table sizes, bit layouts, etc.) are written as `const` inside that function's body. Don't put module constants in the middle of the file
- Inside `mod tests`, from the top: `use`, constants used by the tests, helper functions (functions that build up situations, etc.), `#[test]` functions. Helper functions may go before the `#[test]`s, and the rule of putting callers first doesn't apply

## Errors and panics

- In the game itself (`wasm/src/`), don't use `unwrap` or `expect` (forbidden by clippy). Make impossible states unrepresentable with types, and handle missing values as `Option`
- `panic!` only where it reports, at load time, a mistake by the author of embedded data (`wasm/course/` etc.). Return the details of the mistake as a reason in `Result<_, String>`, and confirm in tests that all the data can be read
- In `build.rs`, the tools in `wasm/examples/`, and tests, `unwrap`, `expect`, and `panic!` are fine. Give `assert!`-family calls in tests a message saying what is being checked

## Tests

- Unit tests go in `#[cfg(test)] mod tests` at the end of the target file. One test module per file. For the process, see the [tdd skill](../skills/tdd/SKILL.md)
- Don't add `pub` or arguments to app code for tests. Reach them from `mod tests` in the same module via `use super::*`
- Build up situations inside the test (add `Rect`s to `World::flat(1000.0)`, etc.). Don't rely on course coordinates
