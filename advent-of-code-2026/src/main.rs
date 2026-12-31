use advent_of_code_2026::*;
use aoc_util::{Solver, cli::Cli};

fn main() {
    let solvers: Vec<Box<dyn Solver>> = vec![
        Box::new(day1::Solve),
        Box::new(day2::Solve),
        Box::new(day3::Solve),
        Box::new(day4::Solve),
        Box::new(day5::Solve),
        Box::new(day6::Solve),
        Box::new(day7::Solve),
        Box::new(day8::Solve),
        Box::new(day9::Solve),
    ];
    Cli::run(solvers);
}
