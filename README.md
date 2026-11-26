# ALNS in Rust

This is a **partial port/adaptation** of the Python library [N-Wouda/ALNS](https://github.com/N-Wouda/ALNS) to the **Rust** programming language.

The original implementation can be found here: [N-Wouda/ALNS](https://github.com/N-Wouda/ALNS).

## Overview
- Implements core components of the ALNS metaheuristic: **destroy operators**, **repair operators**, **acceptance criteria**, and the **operator selection mechanism**.
- Can be used to solve complex combinatorial optimization problems such as TSP, VRP, and others, similar to the Python version.

## Add the crate to your Rust project
```toml
[dependencies]
alns = { git = "https://github.com/bibenga/alns-rs" }
```

or, with Cargo:
```sh
cargo add alns --git https://github.com/bibenga/alns-rs
```

## Example
```rust
use alns::accept::HillClimbing;
use alns::select::RouletteWheel;
use alns::stop::MaxIterations;
use alns::Alns;

let init_sol = MyProblemState::new(/* ... */);

let destroy_operators = vec![destroy_operator1, destroy_operator2];
let repair_operators = vec![repair_operator1, repair_operator2];

let selector = RouletteWheel::new(
    [3.0, 2.0, 1.0, 0.5],
    0.8,
    destroy_operators.len(),
    repair_operators.len(),
    None,
)?;
let acceptor = HillClimbing::new();
let stop = MaxIterations::new(2000);

let mut solver = Alns::new(rng, destroy_operators, repair_operators);
let result = solver.iterate(init_sol, selector, acceptor, stop)?;
// do something with result
```
