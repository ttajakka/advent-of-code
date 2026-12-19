pub mod day1;
pub mod day2;

use aoc_util::{Solver, cli::Cli};

fn main() {
    let solvers: Vec<Box<dyn Solver>> = vec![
        Box::new(day1::Solve::default()),
        Box::new(day2::Solve::default()),
    ];
    Cli::run(solvers);
}
