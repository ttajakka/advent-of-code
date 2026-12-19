use advent_of_code_2026::{day1, day2, day3};
use aoc_util::{Solver, cli::Cli};

fn main() {
    let solvers: Vec<Box<dyn Solver>> = vec![
        Box::new(day1::Solve::default()),
        Box::new(day2::Solve::default()),
        Box::new(day3::Solve::default()),
    ];
    Cli::run(solvers);
}
