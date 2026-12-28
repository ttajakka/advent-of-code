use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let (seed, password_start, password_length) = parse_input(input);

        let password = generate_password(&seed, password_start, password_length);

        password
    }

    fn level2(&self, input: &str) -> String {
        // let seed = "abcde";
        // let password_start = 60;
        // let password_length = 8;

        let (seed, password_start, password_length) = parse_input(input);

        const PASSWORD_START_OFFSET: usize = 100000000000000;

        let password = generate_password(
            &seed,
            PASSWORD_START_OFFSET + password_start,
            password_length,
        );

        password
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

fn length_of_level(initial_length: usize, level: usize) -> usize {
    initial_length + level * (level + 1) / 2
}

fn required_level(initial_length: usize, required_length: usize) -> usize {
    ((((8 * required_length - 8 * initial_length + 1) as f64).sqrt() - 1.0) / 2.0).ceil() as usize
}

fn find_char_at_index_and_level(initial: &str, index: usize, level: usize) -> char {
    let mut level = level;
    let mut index = index;

    while level > 0 {
        let prev_len = length_of_level(initial.len(), level - 1);

        if index >= prev_len {
            index = 2 * level - 2 - (index - prev_len);
        }
        level -= 1;
    }

    initial.chars().nth(index).expect("something's wrong")
}

fn generate_password(seed: &str, password_start: usize, password_length: usize) -> String {
    let level = required_level(seed.len(), password_start + password_length - 1);

    (password_start - 1..password_start - 1 + password_length)
        .map(|i| find_char_at_index_and_level(seed, i, level))
        .collect()
}
