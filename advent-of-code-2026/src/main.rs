use aoc_util::{Solver, cli::Cli};

use advent_of_code_2026::day1;

fn main() {
    let solvers: Vec<Box<dyn Solver>> = vec![Box::new(day1::Solve::default())];
    Cli::run(solvers);
}
