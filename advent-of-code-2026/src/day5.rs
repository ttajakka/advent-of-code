use std::collections::BTreeSet;

use regex::Regex;

use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let buttons = parse_buttons(input);
        let mut values = BTreeSet::new();

        let s = S(0);

        for b1 in buttons.iter() {
            values.insert(s.press(b1).get());

            for b2 in buttons.iter() {
                values.insert(s.press(b1).press(b2).get());

                for b3 in buttons.iter() {
                    values.insert(s.press(b1).press(b2).press(b3).get());
                }
            }
        }

        values.iter().sum::<u32>().to_string()
    }

    fn level2(&self, input: &str) -> String {
        const MAX_DISPLAY: u32 = 9999;
        let buttons = parse_buttons(input);
        // `values` holds values we've seen
        let mut values = BTreeSet::new();
        // `queue` holds values we've seen but haven't used to generate new values yet.
        // Every time a new value is encountered, it's entered into both `values` and `queue`.
        // If we encounter a value that either is too large or is already in `values`,
        // we discard it.
        let mut queue = Vec::new();

        let s = S(0);

        values.insert(s.get());
        queue.push(s);

        while queue.len() > 0 {
            let s = queue.pop().expect("queue wasn't supposed to be empty.");
            for b in buttons.iter() {
                let new = s.press(b);
                if new.get() <= MAX_DISPLAY && values.insert(new.get()) {
                    queue.push(new);
                }
            }
        }

        values.iter().sum::<u32>().to_string()
    }
}

#[derive(Debug)]
enum Button {
    Add(u32),
    Mult(u32),
    Div(u32),
    Subst(u32, u32),
    Oct,
    Bksp,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut out = vec![];

    let add_re = Regex::new(r"\[([0-9])\]").unwrap();
    let mult_re = Regex::new(r"\[\*([0-9])\]").unwrap();
    let div_re = Regex::new(r"\[\/([0-9])\]").unwrap();
    let subst_re = Regex::new(r"\[([0-9])->([0-9])\]").unwrap();
    let oct_re = Regex::new(r"\[oct\]").unwrap();
    let bksp_re = Regex::new(r"\[bksp\]").unwrap();

    for part in input.split_whitespace() {
        if let Some(capture) = add_re.captures(part) {
            let (_, [add]) = capture.extract();
            out.push(Button::Add(add.parse().unwrap()));

            continue;
        }

        if let Some(capture) = mult_re.captures(part) {
            let (_, [mult]) = capture.extract();
            out.push(Button::Mult(mult.parse().unwrap()));

            continue;
        }

        if let Some(capture) = div_re.captures(part) {
            let (_, [div]) = capture.extract();
            out.push(Button::Div(div.parse().unwrap()));

            continue;
        }

        if let Some(capture) = subst_re.captures(part) {
            let (_, [a, b]) = capture.extract();
            out.push(Button::Subst(a.parse().unwrap(), b.parse().unwrap()));

            continue;
        }

        if oct_re.is_match(part) {
            out.push(Button::Oct);

            continue;
        }

        if bksp_re.is_match(part) {
            out.push(Button::Bksp);

            continue;
        }
    }

    out
}

struct S(u32);

impl S {
    fn get(&self) -> u32 {
        let S(inner) = self;
        *inner
    }
    fn press(&self, button: &Button) -> Self {
        let out = match button {
            Button::Add(v) => 10 * self.0 + v,
            Button::Mult(v) => self.0 * v,
            Button::Div(v) => self.0 / v,
            Button::Subst(a, b) => self
                .0
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => {
                let mut new = self.0 % 8;
                let mut old = self.0 / 8;
                let mut power = 10;
                while old > 0 {
                    new = new + power * (old % 8);
                    old /= 8;
                    power *= 10;
                }
                new
            }
            Button::Bksp => self.0 / 10,
        };

        S(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_button_works() {
        assert_eq!(3, S(0).press(&Button::Add(3)).get());
        assert_eq!(33, S(3).press(&Button::Add(3)).get());

        assert_eq!(0, S(0).press(&Button::Mult(11)).get());
        assert_eq!(1353, S(123).press(&Button::Mult(11)).get());

        assert_eq!(16, S(118).press(&Button::Div(7)).get());
        assert_eq!(2, S(16).press(&Button::Div(7)).get());

        assert_eq!(808, S(101).press(&Button::Subst(1, 8)).get());
        assert_eq!(8, S(0).press(&Button::Subst(0, 8)).get());

        assert_eq!(173, S(123).press(&Button::Oct).get());
        assert_eq!(255, S(173).press(&Button::Oct).get());

        assert_eq!(2, S(26).press(&Button::Bksp).get());
        assert_eq!(0, S(2).press(&Button::Bksp).get());
    }
}
