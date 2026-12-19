use core::panic;

use clap::{Parser, Subcommand};

use crate::{
    Level,
    util::{self, Solver},
};

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Solve {
        #[arg(long)]
        submit: bool,
        day: u8,
        level: u8,
    },

    Download {
        #[arg(long)]
        first: u8,
        #[arg(long)]
        last: u8,
    },
}

impl Cli {
    pub fn run(solvers: Vec<Box<dyn Solver>>) {
        let cli = Cli::parse();

        match cli.command {
            Command::Solve { day, level, submit } => {
                if solvers.len() < day as usize {
                    panic!("Not enough solvers! Did you register day {day}?")
                }
                let solver = &solvers[(day - 1) as usize];
                let input = util::load_input(day);

                let level = match level {
                    1 => Level::One,
                    2 => Level::Two,
                    _ => panic!("level must be 1 or 2, but {level} was provided"),
                };
                let answer = match level {
                    Level::One => solver.level1(&input),
                    Level::Two => solver.level2(&input),
                };

                println!("Solution for day {day}, level {level}:");
                println!("{answer}");

                if submit {
                    util::submit(day, level, answer);
                }
            }
            Command::Download { first, last } => {
                (first..=last).for_each(|day| util::download_input(day));
            }
        };
    }
}
