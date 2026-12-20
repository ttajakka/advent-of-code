use aoc_util::Solver;

#[derive(Default)]
pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let mut counter = 0;
        let map = parse_map(input);
        let height = map.len();

        // loop over rows
        for (i, row) in map.iter().enumerate() {
            // loop elements in row
            for (j, c) in row.iter().enumerate() {
                if *c == '#' {
                    // found potential top-left corner
                    // loop over remaining entries in row
                    for k in j + 1..row.len() {
                        if row[k] == '#' {
                            // found potential top-right corner
                            let s = k - j; // sidelength
                            if i + s < height // check there's enough space below
                                && map[i + s][j] == '#' // check bottom corners
                                && map[i + s][k] == '#'
                            {
                                counter += 1; // all four corners match
                            }
                        }
                    }
                }
            }
        }

        counter.to_string()
    }

    fn level2(&self, input: &str) -> String {
        let mut counter = 0;
        let map = parse_map(input);
        let height = map.len();
        let width = map[0].len();

        // loop over rows
        for (i, row) in map.iter().enumerate() {
            // loop elements in row
            for (j, c) in row.iter().enumerate() {
                if *c == '#' {
                    // found potential top or top-most corner
                    // loop over entries to the right and below, look for potential right-most corner
                    // remaining rows, inclusive
                    for i2 in i..height {
                        for j2 in j + 1..width {
                            // remaining columns, exclusive
                            // potential right-most corner
                            if map[i2][j2] == '#' {
                                // displacements in i and j directions
                                let di = i2 - i;
                                let dj = j2 - j;

                                // check left-most corner
                                let (check_i, check_j) =
                                    ((i as i64) + (dj as i64), (j as i64) - (di as i64));
                                if check_i >= height as i64
                                    || check_j < 0
                                    || map[check_i as usize][check_j as usize] != '#'
                                {
                                    continue;
                                }

                                // check bottom-most corner
                                let (check_i, check_j) =
                                    ((i2 as i64) + (dj as i64), (j2 as i64) - (di as i64));
                                if check_i >= height as i64
                                    || check_j < 0
                                    || map[check_i as usize][check_j as usize] != '#'
                                {
                                    continue;
                                }

                                // both corners check out
                                counter += 1;
                            }
                        }
                    }
                }
            }
        }

        counter.to_string()
    }
}

fn parse_map(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}
