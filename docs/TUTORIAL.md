# Ternary for the Rest of Us

*A guided walk from a real problem to the "a-ha" moment.*

---

## Step 1: A Problem That Bugs You

You're building an access control system. A user requests access to a resource. Your model has three clear outcomes:

| Outcome | Meaning |
|---------|---------|
| Allow | User is authorized. Go ahead. |
| Deny | User is blocked. No entry. |
| Pending | Need more info. Escalate to admin. |

You reach for a boolean. Then you realize: **booleans only have two states.**

You could use an enum:

```rust
enum Decision {
    Allow,
    Deny,
    Pending,
}
```

But now you can't do math with it. You can't compose decisions. You can't say "if two out of three reviewers Allow, then Allow." You can't aggregate, you can't cascade, you can't *prove* anything about the system's total state.

This is the binary trap. Every real-world system has at least three relevant states, but we keep forcing them into yes/no because that's what our tools support.

---

## Step 2: The Natural Fit

What if we map those three states onto numbers?

| Decision | Value |
|----------|-------|
| Deny | $-1$ |
| Pending | $0$ |
| Allow | $+1$ |

Now you can *do math* on decisions:

```rust
use ternary_types::Ternary;

fn final_verdict(votes: &[Ternary]) -> Ternary {
    // Sum the votes as ordinary integers, then take the sign
    let sum: i32 = votes.iter().map(|t| t.to_i32()).sum();
    if sum > 0 { Ternary::Positive }
    else if sum < 0 { Ternary::Negative }
    else { Ternary::Neutral }
}

assert_eq!(
    final_verdict(&[Ternary::Positive, Ternary::Positive, Ternary::Negative]),
    Ternary::Positive,
);
```

This works because $\{-1, 0, +1\}$ isn't just an enum — these are the digits of the **balanced ternary number system**, and with arithmetic mod 3 they form the field $Z_3$.

One thing to watch: `+` on `Ternary` is that mod-3 addition, so `+1 + +1` is `-1`. To count votes, convert to integers first, as above.

---

## Step 3: The Conservation Law (The "a-ha" Moment)

Here's where it gets interesting. If every transition in a ternary system is *balanced* — whatever one node gains, another loses — then the **sum of all states** is an invariant. That is a rule you impose on your transitions; the type does not impose it for you.

Visualize a network of five nodes, each holding a ternary value:

```text
Initial state:  [+1,  0, -1, +1, -1]
Sum:            0

Transition 1:  [+1, +1, -1,  0, -1]
Sum:            0  ← still zero!

Transition 2:  [ 0, +1, -1, +1, -1]
Sum:            0  ← still zero!
```

Under that rule the total sum can't change unless something *enters or leaves* the system. This means:

- **You can detect tampering**: If the sum of your system unexpectedly changes, something external affected it.
- **You can prove invariants**: "In this routing algorithm, the number of Positive edges will always equal the number of Negative edges, keeping the total at 0."
- **You can design self-balancing systems**: Any local change propagates as a global adjustment.

You can impose the same rule on bits (keep the number of ones fixed). What the signed digits add is a natural zero to balance around: a gain and a loss cancel.

---

## Step 4: Deeper — Conservation as a Design Principle

This isn't just a curiosity. It's a **design tool**.

When you design a ternary system, you can ask: *"What is conserved here?"*

- **Routing**: is the number of positive edges minus negative edges kept fixed?
- **Voting**: is every vote still counted after votes are regrouped?
- **Budgeting**: is the total allocation unchanged (a zero-sum game)?
- **Game state**: which quantity survives every legal move (think rock-paper-scissors)?

The a-ha moment is this: **you're not just picking three values. When you make your transitions balanced, you get a conservation law that lets you prove things about your system that you could only test before.**

---

## Step 5: Try It Yourself

```rust
use ternary_types::Ternary;

// Define a state vector
let states = [
    Ternary::Positive,
    Ternary::Neutral,
    Ternary::Negative,
    Ternary::Positive,
    Ternary::Negative,
];

// Conservation check: this state starts balanced
let sum: i32 = states.iter().map(|t| t.to_i32()).sum();
println!("System state sum: {}", sum);
assert_eq!(sum, 0);

// Compose two decisions
let decision_a = Ternary::Positive;   // Allow
let decision_b = Ternary::Neutral;    // Pending
let combined = decision_a + decision_b;  // mod-3 addition

println!("Combined: {:?}", combined);
assert_eq!(combined, Ternary::Positive);
```

---

## What's Next?

- **[The crate README](../README.md)** — every type and operation in `ternary-types`.
- **[pincher](https://github.com/SuperInstance/pincher)** — A reflex runtime that uses ternary weights in its routing graph.
- **[SuperInstance](https://github.com/SuperInstance)** — more ternary crates.

Once you see the conservation law, you can't unsee it. **Welcome to the ternary paradigm.**
