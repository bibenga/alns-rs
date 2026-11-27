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

let mut selector = RouletteWheel::new(
    [3.0, 2.0, 1.0, 0.5],
    0.8,
    2,
    2,
    None,
)?;
let mut acceptor = HillClimbing::new();
let mut stop = MaxIterations::new(2000);

let mut solver = Alns::new_with_operators(destroy_operators, repair_operators);
solver.add_destroy_operator(destroy_operator1);
solver.add_destroy_operator(destroy_operator2);
solver.add_repair_operator(repair_operator1);
solver.add_repair_operator(repair_operator2);
let (best, stat) = solver.iterate(&init_sol, &mut select, &mut accept, &mut stop, &mut rng))?;
// do something with result
```
