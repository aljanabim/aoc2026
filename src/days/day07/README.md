# Day 7: Lava Flows

## The puzzle

Each line describes a named 2D location in one of three ways:

| Form | Meaning |
|---|---|
| `A is at x,y` | `A` has known coordinates |
| `B is dx,dy from A` | `B = A + (dx, dy)` |
| `C is between A and B` | `C` is the midpoint of `A` and `B` |

- **Part 1:** find `SHOVEL`.
- **Part 2:** find `X`.

## Part 1: one unknown at a time

`SHOVEL` can be found by solving one line at a time: whenever a line has exactly
one unknown label left, the others give its position.

Two ways to do that:

| | Recursive search from the target | Propagation from the `at` lines |
|---|---|---|
| Idea | Recurse into whatever the target depends on | Start from known points and keep solving any line with one unknown |
| Needs | Reversed relations, recursion, a `seen` set for cycle detection | One loop, optionally a work list |
| Time | Exponential in the worst case (failed paths can't be cached) | Linear with a work list |

Both solve exactly the same set of labels. Propagation is simpler and faster.

### Lessons from the recursive version

- `seen` must hold only the labels **on the current recursion path**, not every
  label ever visited. Otherwise siblings block each other: in
  `X is between B and C` where both `B` and `C` depend on `A`, solving `B` marks
  `A`, and then `C` can't use it.
- Remove the label from `seen` on **every** way out of the function, both
  success and failure.
- Successful positions can be cached per label. Failures can't: they depend
  on the path.

## Part 2: why one-at-a-time reasoning fails

Many labels are defined by more than one line, and those lines tie unknowns
together. For example:

```
M is at 10,10
M is between X and Y
Y is +4,+2 from X
```

No single line pins down `X` or `Y`, yet together they have exactly one
solution. Searching (in either direction) only ever uses one line at a time, so
it gets stuck in the cycle `X → Y → X`.

On the real input:

| Strategy | `X` found? |
|---|---|
| One unknown at a time | no |
| Plus new equations from combining **pairs** of lines about the same label | no |
| Treat every line as a linear equation and solve the whole system | **yes**, a unique and consistent solution |

The deduction for `X` runs through a long chain of combined equations, so no
local rule is enough.

## Part 2: solution as a linear system

Each line is a linear equation. The coefficients are the same for `x` and `y`,
so it's one coefficient matrix with two right-hand sides.

| Line | Row (coefficients) | Right-hand side |
|---|---|---|
| `L is at x,y` | `L: 1` | `(x, y)` |
| `L is dx,dy from S` | `L: 1, S: −1` | `(dx, dy)` |
| `L is between A and B` | `L: 2, A: −1, B: −1` | `(0, 0)` |

### Algorithm

1. Give every label an index (`HashMap<String, usize>`).
2. Turn each line into a sparse row: `HashMap<usize, Frac>` plus a constant
   `(Frac, Frac)`.
3. Gaussian elimination, row by row:
   - cancel out every label in the row that already has a pivot row;
   - if labels remain, pick one as this row's pivot and store the row;
   - if no labels remain, the constant must be `(0, 0)`. If it isn't, the input
     (or the parser) is inconsistent.
4. To resolve a label, start from the row `{label: 1}` and cancel it out against
   the pivots. If only a constant is left, the label is determined and the
   constant (negated, depending on how you write the row) is its position.

Part 1 and part 2 then become `resolve("SHOVEL")` and `resolve("X")`, the same
solver for both.

### Implementation notes (Rust)

- **Use exact fractions.** Elimination creates halves, quarters and so on. Use
  `num_rational::Ratio<i64>`, or a small `Frac { num, den }` with
  `impl Add, Sub, Mul, Div` that reduces by the gcd. Avoid `f64`.
- **Keep rows sparse.** Each line has only 1–3 labels; a dense matrix of
  ~800 × ~900 entries is wasteful.
- **Reuse the parser.** `Location` and `FromStr` from part 1 stay. The reversed
  relations (`Sandwich`), `extend_instructions` and the recursive `explore` are
  no longer needed.
- **Test in layers:** the fraction arithmetic on its own (with `rstest`), then
  each `Location` → row conversion, then the sample input end to end.
