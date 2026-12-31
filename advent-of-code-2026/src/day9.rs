use std::collections::HashSet;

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

#[derive(Debug, Eq, Hash, PartialEq)]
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
    up: Option<bool>,
    left: Option<bool>,
    down: Option<bool>,
    right: Option<bool>,
}

struct GoCounts {
    can: usize,
    cannot: usize,
}

impl CanGo {
    fn count(&self) -> GoCounts {
        let mut can = 0;
        let mut cannot = 0;

        for b in [self.up, self.down, self.left, self.right] {
            match b {
                Some(true) => can += 1,
                Some(false) => cannot += 1,
                None => {}
            }
        }

        GoCounts { can, cannot }
    }

    fn repair(&self) -> Tile {
        // at this point, either two directions are possible or impossible

        let mut possible_tiles: HashSet<_> = [
            Tile::UpLeft,
            Tile::UpDown,
            Tile::UpRight,
            Tile::LeftDown,
            Tile::LeftRight,
            Tile::DownRight,
        ]
        .into();

        if let Some(b) = self.up {
            if b {
                possible_tiles.remove(&Tile::LeftRight);
                possible_tiles.remove(&Tile::LeftDown);
                possible_tiles.remove(&Tile::DownRight);
            } else {
                possible_tiles.remove(&Tile::UpDown);
                possible_tiles.remove(&Tile::UpLeft);
                possible_tiles.remove(&Tile::UpRight);
            };
        };

        if let Some(b) = self.left {
            if b {
                possible_tiles.remove(&Tile::UpDown);
                possible_tiles.remove(&Tile::UpRight);
                possible_tiles.remove(&Tile::DownRight);
            } else {
                possible_tiles.remove(&Tile::UpLeft);
                possible_tiles.remove(&Tile::LeftDown);
                possible_tiles.remove(&Tile::LeftRight);
            };
        };

        if let Some(b) = self.down {
            if b {
                possible_tiles.remove(&Tile::UpLeft);
                possible_tiles.remove(&Tile::UpRight);
                possible_tiles.remove(&Tile::LeftRight);
            } else {
                possible_tiles.remove(&Tile::UpDown);
                possible_tiles.remove(&Tile::LeftDown);
                possible_tiles.remove(&Tile::DownRight);
            };
        };

        if let Some(b) = self.right {
            if b {
                possible_tiles.remove(&Tile::UpLeft);
                possible_tiles.remove(&Tile::UpDown);
                possible_tiles.remove(&Tile::LeftDown);
            } else {
                possible_tiles.remove(&Tile::UpRight);
                possible_tiles.remove(&Tile::LeftRight);
                possible_tiles.remove(&Tile::DownRight);
            };
        };

        possible_tiles
            .into_iter()
            .next()
            .expect("repairing should succeed")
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
        let up = if pos.0 == 0 {
            Some(false)
        } else {
            match self.mb[pos.0 - 1][pos.1] {
                Tile::LeftDown | Tile::UpDown | Tile::DownRight => Some(true),
                Tile::Damaged => None,
                _ => Some(false),
            }
        };

        let left = if pos.1 == 0 {
            Some(false)
        } else {
            match self.mb[pos.0][pos.1 - 1] {
                Tile::UpRight | Tile::LeftRight | Tile::DownRight => Some(true),
                Tile::Damaged => None,
                _ => Some(false),
            }
        };

        let size = self.size();

        let down = if pos.0 == size.0 - 1 {
            Some(false)
        } else {
            match self.mb[pos.0 + 1][pos.1] {
                Tile::UpDown | Tile::UpLeft | Tile::UpRight => Some(true),
                Tile::Damaged => None,
                _ => Some(false),
            }
        };

        let right = if pos.1 == size.1 - 1 {
            Some(false)
        } else {
            match self.mb[pos.0][pos.1 + 1] {
                Tile::UpLeft | Tile::LeftDown | Tile::LeftRight => Some(true),
                Tile::Damaged => None,
                _ => Some(false),
            }
        };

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

        // if the number of possible or impossible directions is not 2, we can't repair
        let counts = can_go.count();
        if counts.can != 2 && counts.cannot != 2 {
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

    #[test]
    fn fill_works_larger() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let mut filled = Mainboard::parse(input);
        filled.fill();

        let output = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        let output = Mainboard::parse(output);

        assert_eq!(output, filled)
    }

    #[test]
    fn fill_and_cost_work() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let mut filled = Mainboard::parse(input);
        filled.fill();

        assert_eq!(1853455, filled.cost())
    }
}
