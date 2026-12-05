use alns::accept::hillclimbing::HillClimbing;
use alns::select::roulettewheel::RouletteWheel;
use alns::stop::maxiterations::MaxIterations;
use alns::{Alns, State, destroy_operators, repair_operators};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, RngExt, SeedableRng};
use rustc_hash::FxHashMap;
use std::cmp::max;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Arc;

// https://alns.readthedocs.io/en/latest/examples/travelling_salesman_problem.html

// cargo install flamegraph
// cargo flamegraph --release --example tsp

// sudo apt install linux-perf
// cargo build --release --example tsp
// perf record --call-graph dwarf -F 999 ./target/release/examples/tsp
// perf report

fn main() -> Result<(), Box<dyn Error>> {
    let mut verbose = false;
    let mut tsp = false;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-v" | "--verbose" => verbose = true,
            "-t" | "--tsp" => tsp = true,
            other => {
                eprintln!("Неизвестный аргумент: {other}");
                std::process::exit(1);
            }
        }
    }

    let nodes: Vec<usize> = (0..COORDS.len()).collect();

    let dists = dists(COORDS);

    let mut rng = StdRng::seed_from_u64(12);

    let init_sol = TspState::new(nodes, dists);
    let init_sol = greedy_repair(init_sol, &mut rng)?;

    println!("optimal solution: 564");
    println!("initial solution: {:.4}", init_sol.objective());

    let destroy_operator_names = ["randomRemoval", "pathRemoval", "worstRemoval"];
    // let destroy_operators: Vec<Box<dyn DestroyOperator<TspState>>> = vec![
    //     Box::new(random_removal),
    //     Box::new(path_removal),
    //     Box::new(worst_removal),
    // ];
    let destroy_operators = destroy_operators![random_removal, path_removal, worst_removal];

    let repair_operator_names = ["greedyRepair"];
    // let repair_operators: Vec<Box<dyn RepairOperator<TspState>>> = vec![Box::new(greedy_repair)];
    let repair_operators = repair_operators![greedy_repair];

    let mut select = RouletteWheel::new(
        [3.0, 2.0, 1.0, 0.5],
        0.8,
        destroy_operators.len(),
        repair_operators.len(),
        None,
    )?;

    let mut accept = HillClimbing::new();

    let mut stop = MaxIterations::new(2000);

    // let mut alns: Alns<TspState> = Alns::new();
    let mut alns = Alns::new_with_operators(destroy_operators, repair_operators);
    alns.set_objective_collecting(verbose);

    // alns.enable_objective_collecting();

    // alns.add_destroy_operator(random_removal);
    // alns.add_destroy_operator(path_removal);
    // alns.add_destroy_operator(worst_removal);

    // alns.add_repair_operator(greedy_repair);

    // alns.set_listener(|outcome, state: &TspState| {
    //     println!("{}: {}", outcome, state.objective());
    //     Ok(())
    // });

    // alns.set_listener(DebugListener::new());

    let (best, stat) = alns.iterate(&init_sol, &mut select, &mut accept, &mut stop, &mut rng)?;

    println!("best solution: {:.4}", best.objective());

    println!(
        "statistics: IterationCount={}; TotalRuntime={:?}",
        stat.iteration_count(),
        stat.total_runtime(),
    );

    let destroy_operator_counts = stat.destroy_operator_counts();
    println!("  destroy operators");
    for (i, name) in destroy_operator_names.iter().enumerate() {
        println!("    {}: {:>14} - {}", i, name, destroy_operator_counts[i]);
    }

    let repair_operator_counts = stat.repair_operator_counts();
    println!("  repair operators");
    for (i, name) in repair_operator_names.iter().enumerate() {
        println!("    {}: {:>14} - {}", i, name, repair_operator_counts[i]);
    }

    if !stat.objectives().is_empty() {
        println!("objectives");
        for (i, o) in stat.objectives().iter().enumerate() {
            println!("{:4}: {:>9.2?} - {:.4}", i, o.elapsed_time, o.objective);
        }
    } else {
        println!("the objectives were not collected");
    }

    // fs::create_dir_all("examples/tsp")?;
    if tsp {
        write_dot_file("examples/tsp.dot", COORDS, &best.edges)?;
    }

    Ok(())
}

// -----------------------------------------------------------------------------
// TSP data
// -----------------------------------------------------------------------------

const COORDS: &[[f64; 2]] = &[
    [0.0, 13.0],
    [0.0, 26.0],
    [0.0, 27.0],
    [0.0, 39.0],
    [2.0, 0.0],
    [5.0, 13.0],
    [5.0, 19.0],
    [5.0, 25.0],
    [5.0, 31.0],
    [5.0, 37.0],
    [5.0, 43.0],
    [5.0, 8.0],
    [8.0, 0.0],
    [9.0, 10.0],
    [10.0, 10.0],
    [11.0, 10.0],
    [12.0, 10.0],
    [12.0, 5.0],
    [15.0, 13.0],
    [15.0, 19.0],
    [15.0, 25.0],
    [15.0, 31.0],
    [15.0, 37.0],
    [15.0, 43.0],
    [15.0, 8.0],
    [18.0, 11.0],
    [18.0, 13.0],
    [18.0, 15.0],
    [18.0, 17.0],
    [18.0, 19.0],
    [18.0, 21.0],
    [18.0, 23.0],
    [18.0, 25.0],
    [18.0, 27.0],
    [18.0, 29.0],
    [18.0, 31.0],
    [18.0, 33.0],
    [18.0, 35.0],
    [18.0, 37.0],
    [18.0, 39.0],
    [18.0, 41.0],
    [18.0, 42.0],
    [18.0, 44.0],
    [18.0, 45.0],
    [25.0, 11.0],
    [25.0, 15.0],
    [25.0, 22.0],
    [25.0, 23.0],
    [25.0, 24.0],
    [25.0, 26.0],
    [25.0, 28.0],
    [25.0, 29.0],
    [25.0, 9.0],
    [28.0, 16.0],
    [28.0, 20.0],
    [28.0, 28.0],
    [28.0, 30.0],
    [28.0, 34.0],
    [28.0, 40.0],
    [28.0, 43.0],
    [28.0, 47.0],
    [32.0, 26.0],
    [32.0, 31.0],
    [33.0, 15.0],
    [33.0, 26.0],
    [33.0, 29.0],
    [33.0, 31.0],
    [34.0, 15.0],
    [34.0, 26.0],
    [34.0, 29.0],
    [34.0, 31.0],
    [34.0, 38.0],
    [34.0, 41.0],
    [34.0, 5.0],
    [35.0, 17.0],
    [35.0, 31.0],
    [38.0, 16.0],
    [38.0, 20.0],
    [38.0, 30.0],
    [38.0, 34.0],
    [40.0, 22.0],
    [41.0, 23.0],
    [41.0, 32.0],
    [41.0, 34.0],
    [41.0, 35.0],
    [41.0, 36.0],
    [48.0, 22.0],
    [48.0, 27.0],
    [48.0, 6.0],
    [51.0, 45.0],
    [51.0, 47.0],
    [56.0, 25.0],
    [57.0, 12.0],
    [57.0, 25.0],
    [57.0, 44.0],
    [61.0, 45.0],
    [61.0, 47.0],
    [63.0, 6.0],
    [64.0, 22.0],
    [71.0, 11.0],
    [71.0, 13.0],
    [71.0, 16.0],
    [71.0, 45.0],
    [71.0, 47.0],
    [74.0, 12.0],
    [74.0, 16.0],
    [74.0, 20.0],
    [74.0, 24.0],
    [74.0, 29.0],
    [74.0, 35.0],
    [74.0, 39.0],
    [74.0, 6.0],
    [77.0, 21.0],
    [78.0, 10.0],
    [78.0, 32.0],
    [78.0, 35.0],
    [78.0, 39.0],
    [79.0, 10.0],
    [79.0, 33.0],
    [79.0, 37.0],
    [80.0, 10.0],
    [80.0, 41.0],
    [80.0, 5.0],
    [81.0, 17.0],
    [84.0, 20.0],
    [84.0, 24.0],
    [84.0, 29.0],
    [84.0, 34.0],
    [84.0, 38.0],
    [84.0, 6.0],
    [107.0, 27.0],
];

// -----------------------------------------------------------------------------
// Distance matrix
// -----------------------------------------------------------------------------

fn dists(coords: &[[f64; 2]]) -> Vec<Vec<f64>> {
    coords
        .iter()
        .map(|a| {
            coords
                .iter()
                .map(|b| euclidean(a[0], a[1], b[0], b[1]))
                .collect()
        })
        .collect()
}

fn euclidean(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}

// -----------------------------------------------------------------------------
// State
// -----------------------------------------------------------------------------

#[derive(Clone)]
struct TspState {
    nodes: Arc<Vec<usize>>,
    dists: Arc<Vec<Vec<f64>>>,
    edges: FxHashMap<usize, usize>,
    route_length: f64,
}

impl TspState {
    fn new(nodes: Vec<usize>, dists: Vec<Vec<f64>>) -> Self {
        Self {
            nodes: Arc::new(nodes),
            dists: Arc::new(dists),
            edges: FxHashMap::default(),
            route_length: f64::NAN,
        }
    }

    fn fork(&self) -> Self {
        Self {
            nodes: self.nodes.clone(),
            dists: self.dists.clone(),
            edges: self.edges.clone(),
            route_length: f64::NAN,
        }
    }

    fn calculate_objective(&mut self) {
        let mut v = 0.0;
        let mut from = 0;
        let n = self.edges.len();
        let mut steps: usize = 0;
        loop {
            let to = self.edges[&from];
            if to == 0 {
                break;
            }
            v += self.dists[from][to];
            from = to;
            steps += 1;
            if steps > n {
                panic!(
                    "Algorithm bug: infinite loop detected in calculate_objective \
                    (route exceeded {} steps, edges contain a cycle that does not return to node 0)",
                    n
                );
            }
        }
        self.route_length = v;
    }
}

impl State for TspState {
    fn objective(&self) -> f64 {
        self.route_length
    }
}

// -----------------------------------------------------------------------------
// Repair operators
// -----------------------------------------------------------------------------

fn greedy_repair(mut destroyed: TspState, rng: &mut dyn Rng) -> Result<TspState, Box<dyn Error>> {
    let mut visited = vec![false; destroyed.nodes.len()];

    for &v in destroyed.edges.values() {
        visited[v] = true;
    }

    let mut nodes = destroyed.nodes.to_vec();
    nodes.shuffle(rng);

    while destroyed.edges.len() != destroyed.nodes.len() {
        let node = nodes
            .iter()
            .copied()
            .find(|other| !destroyed.edges.contains_key(other))
            .ok_or_else(|| std::io::Error::other("node not found"))?;

        let unvisited: Vec<usize> = destroyed
            .nodes
            .iter()
            .copied()
            .filter(|&other| {
                other != node && !visited[other] && !would_form_subcycle(node, other, &destroyed)
            })
            .collect();

        if unvisited.is_empty() {
            return Err(std::io::Error::other("unvisited is empty").into());
        }

        let nearest = *unvisited
            .iter()
            .min_by(|&&a, &&b| destroyed.dists[node][a].total_cmp(&destroyed.dists[node][b]))
            .unwrap();

        destroyed.edges.insert(node, nearest);
        visited[nearest] = true;
    }

    let mut repaired = destroyed;

    repaired.calculate_objective();

    Ok(repaired)
}

fn would_form_subcycle(from_node: usize, mut to_node: usize, state: &TspState) -> bool {
    for step in 1..state.nodes.len() {
        let Some(&next) = state.edges.get(&to_node) else {
            return false;
        };

        to_node = next;

        if from_node == to_node && step != state.nodes.len() - 1 {
            return true;
        }
    }

    false
}

// -----------------------------------------------------------------------------
// Destroy operators
// -----------------------------------------------------------------------------

const DEGREE_OF_DESTRUCTION: f64 = 0.1;

fn edges_to_remove(state: &TspState) -> usize {
    let n = (state.edges.len() as f64 * DEGREE_OF_DESTRUCTION) as usize;
    // if n == 0 { 1 } else { n }
    max(n, 1)
}

fn random_removal(state: &TspState, rng: &mut dyn Rng) -> Result<TspState, Box<dyn Error>> {
    let mut destroyed = state.fork();

    let to_remove = edges_to_remove(&destroyed);

    let mut removed = 0;

    while removed != to_remove {
        let idx = rng.random_range(0..destroyed.nodes.len());
        let node = destroyed.nodes[idx];

        if destroyed.edges.remove(&node).is_some() {
            removed += 1;
        }
    }

    Ok(destroyed)
}

fn path_removal(state: &TspState, rng: &mut dyn Rng) -> Result<TspState, Box<dyn Error>> {
    let mut destroyed = state.fork();

    let node_idx = rng.random_range(0..destroyed.nodes.len());
    let mut node = destroyed.nodes[node_idx];

    let to_remove = edges_to_remove(&destroyed);

    for _ in 0..to_remove {
        let next_node = destroyed
            .edges
            .remove(&node)
            .ok_or_else(|| std::io::Error::other("edge not found during path removal"))?;

        node = next_node;
    }

    Ok(destroyed)
}

fn worst_removal(state: &TspState, _rng: &mut dyn Rng) -> Result<TspState, Box<dyn Error>> {
    let mut destroyed = state.fork();

    let mut worst_edges = destroyed.nodes.to_vec();

    worst_edges.sort_by(|&a, &b| {
        let dist_a = destroyed.dists[a][destroyed.edges[&a]];
        let dist_b = destroyed.dists[b][destroyed.edges[&b]];

        dist_a.total_cmp(&dist_b)
    });

    let to_remove = edges_to_remove(&destroyed);

    for idx in 0..to_remove {
        let node = worst_edges[worst_edges.len() - (idx + 1)];
        destroyed.edges.remove(&node);
    }

    Ok(destroyed)
}

// -----------------------------------------------------------------------------
// Dot file
// -----------------------------------------------------------------------------

#[allow(dead_code)]
fn write_dot_file(
    filename: &str,
    nodes: &[[f64; 2]],
    edges: &FxHashMap<usize, usize>,
) -> Result<(), Box<dyn Error>> {
    const K: f64 = 3.0;

    let nodes: Vec<[f64; 2]> = nodes.iter().map(|n| [n[0] * K, n[1] * K]).collect();

    let min_x = nodes.iter().map(|n| n[0]).fold(f64::INFINITY, f64::min);
    let min_y = nodes.iter().map(|n| n[1]).fold(f64::INFINITY, f64::min);
    let max_x = nodes.iter().map(|n| n[0]).fold(f64::NEG_INFINITY, f64::max);
    let max_y = nodes.iter().map(|n| n[1]).fold(f64::NEG_INFINITY, f64::max);

    let width = max_x - min_x;
    let height = max_y - min_y;
    if width == 0.0 {
        return Err(std::io::Error::other("zero width").into());
    }
    if height == 0.0 {
        return Err(std::io::Error::other("zero height").into());
    }

    let file = File::create(filename)?;
    let mut f = BufWriter::new(file);

    writeln!(f, "digraph G {{")?;

    writeln!(f, "  graph [size=\"{width},{height}!\", dpi=20.0];")?;

    let fontsize = 48;
    let node_size = 2;

    for (i, n) in nodes.iter().enumerate() {
        let x = n[0] - min_x;
        let y = n[1] - min_y;

        writeln!(
            f,
            "  {i} [label=\"{i}\", fontsize={fontsize}, pos=\"{x},{y}!\", shape=circle, width={node_size}, height={node_size}, fixedsize=true];"
        )?;
    }

    let arrowsize = 4;
    let penwidth = 3;

    for (&from, &to) in edges {
        writeln!(
            f,
            "  {from} -> {to} [arrowsize={arrowsize}, penwidth={penwidth}];"
        )?;
    }

    writeln!(f, "}}")?;

    Ok(())
}
