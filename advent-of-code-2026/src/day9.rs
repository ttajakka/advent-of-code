use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let mut mb = Mainboard::parse(input);

        mb.fill();

        mb.cost().to_string()
    }

    fn level2(&self, _input: &str) -> String {
        todo!()
    }
}

#[derive(Debug, PartialEq)]
enum Tile {
    UpLeft,
    UpDown,
    UpRight,
    LeftDown,
    LeftRight,
    DownRight,
    Obstruction,
    Damaged,
}

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            'J' => Self::UpLeft,
            '|' => Self::UpDown,
            'L' => Self::UpRight,
            '7' => Self::LeftDown,
            '-' => Self::LeftRight,
            'F' => Self::DownRight,
            '#' => Self::Obstruction,
            '.' => Self::Damaged,

            _ => panic!("no such tile"),
        }
    }

    fn cost(&self) -> usize {
        match self {
            Tile::UpLeft => 13,
            Tile::UpDown => 2,
            Tile::UpRight => 11,
            Tile::LeftDown => 7,
            Tile::LeftRight => 3,
            Tile::DownRight => 5,
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
        }
    }
}

struct CanGo {
    up: bool,
    left: bool,
    down: bool,
    right: bool,
}

impl CanGo {
    fn count(&self) -> usize {
        usize::from(self.up)
            + usize::from(self.left)
            + usize::from(self.down)
            + usize::from(self.right)
    }

    fn repair(&self) -> Tile {
        // at this point, only two members should be `true`

        if self.up {
            if self.left {
                return Tile::UpLeft;
            } else if self.down {
                return Tile::UpDown;
            } else if self.right {
                return Tile::UpRight;
            }
        }

        if self.left {
            if self.down {
                return Tile::LeftDown;
            } else if self.right {
                return Tile::LeftRight;
            }
        }

        if self.down {
            if self.right {
                return Tile::DownRight;
            }
        }

        panic!("repairing should succeed")
    }
}

#[derive(Debug, PartialEq)]
struct Mainboard {
    mb: Vec<Vec<Tile>>,
}

impl Mainboard {
    fn parse(input: &str) -> Self {
        let mb = input
            .lines()
            .map(|l| l.chars().map(Tile::from_char).collect())
            .collect();

        Self { mb }
    }

    fn size(&self) -> (usize, usize) {
        (self.mb.len(), self.mb[0].len())
    }

    fn cost(&self) -> usize {
        let mut sum = 0;
        for (i, row) in self.mb.iter().enumerate() {
            for (j, tile) in row.iter().enumerate() {
                let position_factor = (i + 1) + 1000 * j;
                sum += position_factor * tile.cost();
            }
        }

        sum
    }

    fn can_go(&self, pos: (usize, usize)) -> CanGo {
        let up = pos.0 > 0
            && [Tile::UpLeft, Tile::UpDown, Tile::UpRight].contains(&self.mb[pos.0 - 1][pos.1]);

        let left = pos.1 > 0
            && [Tile::LeftDown, Tile::LeftRight, Tile::UpLeft].contains(&self.mb[pos.0][pos.1 - 1]);

        let size = self.size();

        let down = pos.0 < size.0 - 1
            && [Tile::DownRight, Tile::UpDown, Tile::LeftDown].contains(&self.mb[pos.0 + 1][pos.1]);

        let right = pos.1 < size.1 - 1
            && [Tile::DownRight, Tile::UpDown, Tile::LeftDown].contains(&self.mb[pos.0][pos.1 + 1]);

        CanGo {
            up,
            left,
            down,
            right,
        }
    }

    /// returns `true` if the tile's value changes, `false` otherwise
    fn try_to_repair(&mut self, pos: (usize, usize)) -> bool {
        if self.mb[pos.0][pos.1] != Tile::Damaged {
            // not a damaged tile, nothing to do and nothing changes
            return false;
        }

        // find directions that accept connections from this tile
        let can_go = self.can_go(pos);

        // if the number of directions is not 2, we can't repair
        if can_go.count() != 2 {
            return false;
        }

        self.mb[pos.0][pos.1] = can_go.repair();

        true
    }

    fn rewind_to_index(&self, current: (usize, usize)) -> (usize, usize) {
        if current.0 > 0 && self.mb[current.0 - 1][current.1] == Tile::Damaged {
            // if tile above is damaged, jump there
            (current.0 - 1, current.1)
        } else if current.1 > 0 && self.mb[current.0][current.1 - 1] == Tile::Damaged {
            // if tile to the left is damaged, jump there
            (current.0, current.1 - 1)
        } else {
            // otherwise, continue from here
            current
        }
    }

    fn fill(&mut self) {
        // initial position
        let mut pos = (0, 0);
        let size = self.size();

        loop {
            println!("{:?}", pos);
            // try to replace current tile (if damaged) by a trace
            let repaired = self.try_to_repair(pos);

            // if tile got changed, figure out where to rewind
            if repaired {
                pos = self.rewind_to_index(pos);
            } else if pos.1 == size.1 - 1 {
                pos = (pos.0 + 1, 0);
            } else {
                pos = (pos.0, pos.1 + 1);
            }

            // break out if we've gone past the bottom -- everything is now labeled
            if pos.0 == size.0 {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mainboard_parse_works() {
        let input = "F-7
|#|
L-J";

        let parsed = Mainboard::parse(input);
        let expected = Mainboard {
            mb: vec![
                vec![Tile::DownRight, Tile::LeftRight, Tile::LeftDown],
                vec![Tile::UpDown, Tile::Obstruction, Tile::UpDown],
                vec![Tile::UpRight, Tile::LeftRight, Tile::UpLeft],
            ],
        };

        assert_eq!(parsed, expected);
    }

    #[test]
    fn mainboard_cost_works() {
        let input = "F-7
|#|
L-J";

        let parsed = Mainboard::parse(input);

        assert_eq!(50104, parsed.cost());
    }

    #[test]
    fn fill_works_small() {
        let input = "...#..
......
F...F.
L..7..
......
...#..";

        let mut filled = Mainboard::parse(input);
        filled.fill();

        let output = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        let output = Mainboard::parse(output);

        assert_eq!(output, filled)
    }
}
