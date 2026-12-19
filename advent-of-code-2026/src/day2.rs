use aoc_util::Solver;

#[derive(Default)]
pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let steps: Vec<_> = input
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(|c| convert_color_to_position(c))
            .collect();

        let answer = distance(&steps);

        answer.to_string()
    }

    fn level2(&self, input: &str) -> String {
        let mut steps: Vec<_> = input
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(|c| convert_color_to_position(c))
            .collect();

        steps.sort();
        steps.reverse();
        let answer = distance(&steps);

        answer.to_string()
    }
}

fn convert_color_to_position(c: char) -> i8 {
    match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => panic!(),
    }
}

fn distance(input: &[i8]) -> u32 {
    let mut sum = 0;
    let mut previous = 6; // start at an 'r'
    for c in input {
        let current = *c;
        let diff = current - previous;
        sum += if diff > 0 {
            diff as u32
        } else {
            (diff + 6) as u32
        };
        previous = current;
    }

    sum
}
