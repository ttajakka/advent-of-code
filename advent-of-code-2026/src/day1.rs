use std::collections::HashMap;

use aoc_util::Solver;

#[derive(Default)]
pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: String) -> String {
        let mut counts = get_counts(input);

        counts.sort_by(|(_i1, c1), (_i2, c2)| c2.cmp(c1));
        let answer = (counts[0].0 * counts[1].0 * counts[2].0).to_string();

        answer
    }

    fn level2(&self, input: String) -> String {
        let mut counts = get_counts(input);

        counts.sort_by(|(_i1, c1), (_i2, c2)| c1.cmp(c2));
        let answer = (counts[0].0 * counts[1].0 * counts[2].0).to_string();

        answer
    }
}

fn get_counts(input: String) -> Vec<(u32, i32)> {
    let input: Vec<u32> = input
        .lines()
        .map(|l| l.parse().expect("entry should be parseable"))
        .collect();

    let mut counts = HashMap::new();

    input.into_iter().for_each(|i| {
        counts
            .entry(i)
            .and_modify(|e| {
                *e += 1;
            })
            .or_insert(1);
    });

    counts.into_iter().collect()
}
