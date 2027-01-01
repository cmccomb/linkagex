# linkagex cookbook

Run the recipe from a checkout of this crate. The Rust source shows the
inputs, calculation, and numerical checks.

## Four-bar position sweep

### Problem

Find how the rocker tip moves as the input crank turns.

### Run

```sh
cargo run --locked --example four_bar_sweep
```

[Runnable Rust source](examples/four_bar_sweep.rs)

### Inputs and units

The ground and coupler are 3 m long. The crank and rocker are 0.5 m.
Sample 30°, 90°, and 150° in radians on the left assembly branch.

### Expected results

The rocker tip moves from x ≈ 3.433 m through x = 3 m to x ≈ 2.567 m.
The example checks x and y against the parallelogram geometry.

### How it works

On this assembly the rocker and crank are parallel. The rocker tip
equals the fixed rocker pivot plus the 0.5 m crank vector.
`sweep` yields a pose or an error for each input.

### Combine with EngX

Use the horizontal rocker position as a load location for [framex](https://github.com/cmccomb/framex)
in the [linkage-loaded deck](https://github.com/cmccomb/engx/blob/main/examples/linkage_loaded_deck.md).
