use std::collections::{BTreeMap, BTreeSet};

use aoc_util::Solver;

pub struct Solve;

impl Solver for Solve {
    fn level1(&self, input: &str) -> String {
        let graph = Graph::parse(input);

        let coordinate_map = graph.create_coordinate_map();

        let sidelength = graph.sidelength();
        coordinate_map[sidelength / 2][sidelength / 2].to_string()
    }

    fn level2(&self, _input: &str) -> String {
        todo!()
    }
}

#[derive(Default, Debug)]
struct Node {
    // each vertex can have at most 4 incident edges
    // reserve 4 slots and keep track of the count
    edge_count: usize,
    edges: [u32; 4],
    // coordinates: Option<(usize, usize)>,
}

impl Node {
    fn add(&mut self, edge: u32) {
        // self.count conincides with the index of the first available slot
        self.edges[self.edge_count] = edge;
        self.edge_count += 1;
    }
}

type NodeLabel = u32;

struct Graph {
    // inner represents the nodes of the graph
    // keys are node labels, values are edges incident to the node
    inner: BTreeMap<NodeLabel, Node>,
}

impl Graph {
    fn sidelength(&self) -> usize {
        self.inner.len().isqrt()
    }

    fn parse(input: &str) -> Self {
        let mut inner = BTreeMap::new();

        // match on sequences of digits
        for l in input.lines() {
            let mut parts = l.split(&['-', ',']);
            let source: u32 = parts.next().unwrap().parse().unwrap();

            for target in parts.map(|t| t.parse::<u32>().unwrap()) {
                // suboptimal: gets source ref every time. But this makes the borrow checker happy
                let source_edges = inner.entry(source).or_insert(Node::default());
                source_edges.add(target);

                let target_edges = inner.entry(target).or_insert(Node::default());
                target_edges.add(source);
            }
        }

        Self { inner }
    }

    fn get_corner(&self) -> u32 {
        for (node, edges) in &self.inner {
            if edges.edge_count == 2 {
                return *node;
            }
        }
        panic!()
    }

    fn create_coordinate_map(&self) -> Vec<Vec<u32>> {
        let sidelength = self.sidelength();
        // `map` keeps track of coordinates assigned to nodes.
        // `labeled` keeps track of those nodes that have been assigned coordinates.
        let mut coordinate_map: Vec<Vec<Option<u32>>> = vec![vec![None; sidelength]; sidelength];
        let mut labeled = BTreeSet::new();

        // Find a corner to act as the starting point.
        let mut current_label = self.get_corner();

        // Assign coordinates to the starting corner and its two neighbors.
        let mut pos = (0, 0);
        coordinate_map[pos.0][pos.1] = Some(current_label);
        labeled.insert(current_label);

        loop {
            // we've arrived at the node just above the bottom right corner, so everything is labeled
            if pos == (sidelength - 1, sidelength - 1) {
                break;
            }

            let current_node = &self.inner[&current_label];

            // If we're somewhere along the top of the grid (and not at the last one),
            // look for neighbor with less than 3 edges -- that gives the next node along the top.
            if pos.0 == 0 && pos.1 < sidelength - 1 {
                for edge_idx in 0..current_node.edge_count {
                    let next_node = current_node.edges[edge_idx];
                    if self.inner[&next_node].edge_count < 4 && !labeled.contains(&next_node) {
                        // this is our next node along the edge
                        coordinate_map[pos.0][pos.1 + 1] = Some(next_node);
                        labeled.insert(next_node);
                        break;
                    }
                }
            }

            // Regardless of position, look for edge with all 4 neighbors -- that
            // will be the one down from the current position.
            for next_node_index in 0..current_node.edge_count {
                let next_node = current_node.edges[next_node_index];
                if !labeled.contains(&next_node) {
                    // this is node straight down, the others have been labeled
                    coordinate_map[pos.0 + 1][pos.1] = Some(next_node);
                    labeled.insert(next_node);
                    break;
                }
            }

            // update current position and label
            pos = if pos.0 == sidelength - 1 {
                // `pos` is on bottom row
                // => transpose and move down one step
                (pos.1 + 1, pos.0)
            } else if pos.1 == 0 {
                // `pos` is on left column
                // => transpose and move right one step
                (pos.1, pos.0 + 1)
            } else {
                // `pos` is somewhere else => move diagonally down and left
                (pos.0 + 1, pos.1 - 1)
            };

            current_label =
                coordinate_map[pos.0][pos.1].expect("next node should have been labeled already");
        }

        coordinate_map
            .into_iter()
            .map(|row| row.into_iter().map(|c| c.unwrap()).collect())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level1_small_input() {
        let input = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        let out = Solve.level1(input);
        assert_eq!("6", out);
    }
}
