use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let (seed, password_start, password_length) = parse_input(input);

        let password = genereate_password(&seed, password_start, password_length);

        password
    }

    fn level2(&self, _input: &str) -> String {
        todo!()
    }
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let lines: Vec<_> = input.lines().collect();
    let seed = lines[0].split_whitespace().collect::<Vec<_>>()[1].to_string();

    let password_start: usize = lines[1].split_whitespace().collect::<Vec<_>>()[2]
        .parse()
        .unwrap();
    let password_length: usize = lines[2].split_whitespace().collect::<Vec<_>>()[2]
        .parse()
        .unwrap();

    (seed, password_start, password_length)
}

fn genereate_password(seed: &str, password_start: usize, password_length: usize) -> String {
    let mut input = seed.to_string();

    let mut n: usize = 1;
    while input.len() < password_start + password_length - 1 {
        let slice: String = input[n - 1..n - 1 + n].chars().rev().collect();
        input += &slice;

        n += 1;
    }

    input[password_start - 1..password_start - 1 + password_length].to_string()
}
