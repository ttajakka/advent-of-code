use std::collections::HashMap;

use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let pointcloud = PointCloud::parse(input);

        let shovel_coordinates = pointcloud.resolve_coordinates(&"SHOVEL".to_string());

        format!("{},{}", shovel_coordinates.0, shovel_coordinates.1)
    }

    fn level2(&self, _input: &str) -> String {
        todo!()
    }
}

#[derive(Clone)]
struct Coordinates(i32, i32);

impl Coordinates {
    fn add(&self, other: &Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }

    fn midpoint(&self, other: Coordinates) -> Coordinates {
        Self((self.0 + other.0) / 2, (self.1 + other.1) / 2)
    }
}

type Label = String;

enum Location {
    Plain(Coordinates),
    Offset(Label, Coordinates),
    Midpoint(Label, Label),
}

impl Location {
    fn parse(input: &str) -> (String, Self) {
        let parts: Vec<&str> = input.split(&[' ', ',']).collect();
        let label = parts[0].to_owned();

        let location = if input.contains(&"at") {
            let coordinates = Coordinates(parts[3].parse().unwrap(), parts[4].parse().unwrap());
            Location::Plain(coordinates)
        } else if input.contains(&"from") {
            let coordinates = Coordinates(parts[2].parse().unwrap(), parts[3].parse().unwrap());
            let dest = parts[5].to_owned();

            Location::Offset(dest, coordinates)
        } else if input.contains(&"between") {
            let first = parts[3].to_owned();
            let second = parts[5].to_owned();

            Location::Midpoint(first, second)
        } else {
            panic!("unparseable line")
        };

        return (label, location);
    }
}

struct PointCloud {
    points: HashMap<Label, Location>,
}

impl PointCloud {
    fn parse(input: &str) -> Self {
        let mut points = HashMap::new();

        for l in input.lines() {
            let (label, location) = Location::parse(l);
            points.insert(label, location);
        }

        Self { points }
    }

    fn resolve_coordinates(&self, label: &Label) -> Coordinates {
        let point = &self.points[label];

        match &point {
            Location::Plain(coords) => coords.clone(),
            Location::Offset(next_label, offset) => {
                let next_coords = self.resolve_coordinates(next_label);
                next_coords.add(offset)
            }
            Location::Midpoint(first, second) => {
                let first_coords = self.resolve_coordinates(first);
                let second_coords = self.resolve_coordinates(second);
                first_coords.midpoint(second_coords)
            }
        }
    }
}
