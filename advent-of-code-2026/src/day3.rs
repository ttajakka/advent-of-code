use aoc_util::Solver;

#[derive(Default)]
pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let mut counter = 0;
        let map = parse_map(input);
        for (i, row) in map.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                if *c == '#' {
                    for k in j + 1..row.len() {
                        if row[k] == '#' {
                            let side = k - j;
                            if i + side < map.len()
                                && map[i + side][j] == '#'
                                && map[i + side][k] == '#'
                            {
                                counter += 1;
                            }
                        }
                    }
                }
            }
        }
        let answer = counter.to_string();

        answer
    }

    fn level2(&self, _input: &str) -> String {
        todo!()
    }
}

fn parse_map(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}
