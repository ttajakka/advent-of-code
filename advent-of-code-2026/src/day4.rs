use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        input
            .lines()
            .fold(0, |acc, line| acc + fewest_instructions(line))
            .to_string()
    }

    fn level2(&self, input: &str) -> String {
        let barcode = input.replace("\n", "");

        fewest_instructions(&barcode).to_string()
    }
}

fn fewest_instructions(barcode: &str) -> usize {
    let mut out = 1;

    // n denotes the potential shortest length of the pattern
    'outer: for n in 1..=barcode.len() {
        let mut slots: Vec<Option<char>> = vec![None; n];
        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }

            if let Some(d) = slots[i % n] {
                if d != c {
                    continue 'outer;
                }
            } else {
                slots[i % n] = Some(c);
            }
        }

        out = n;
        break;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fewest_instructions_works() {
        let barcode = "rgbrgbrgbr";
        assert_eq!(3, fewest_instructions(barcode));

        let barcode = "?rv";
        assert_eq!(2, fewest_instructions(barcode));

        let barcode = "o??v???y";
        assert_eq!(5, fewest_instructions(barcode));

        let barcode = "??bg?v??";
        assert_eq!(4, fewest_instructions(barcode));
    }
}
