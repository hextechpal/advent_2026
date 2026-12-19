use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

type LightId = usize;
struct Graph {
    adj: HashMap<LightId, HashSet<LightId>>,
}

impl Graph {
    fn new() -> Self {
        Graph {
            adj: HashMap::new(),
        }
    }

    fn insert(&mut self, id: LightId, edges: Vec<LightId>) {
        let edges = edges.into_iter().collect::<HashSet<_>>();
        self.adj
            .entry(id)
            .and_modify(|en| en.extend(edges.clone()))
            .or_insert(edges.clone());

        edges.iter().for_each(|ed| {
            self.adj
                .entry(*ed)
                .and_modify(|en| {
                    en.insert(id);
                })
                .or_insert(HashSet::from([id]));
        })
    }

    fn centroid(&self) -> LightId {
        println!("{:?}", self.adj);
        let mut graph = self.adj.clone();
        let mut corners = HashSet::new();

        for (node, edges) in &self.adj {
            if edges.len() == 2 {
                corners.insert(*node);
            }
        }

        while corners.len() > 2 {
            println!("corners: {:?}", corners);
            let mut new_corners: HashSet<LightId> = HashSet::new();
            for curr in corners {
                let edges = graph.get(&curr).unwrap().clone();
                for edge in edges {
                    new_corners.insert(edge);
                    graph.entry(edge).and_modify(|e| {
                        e.remove(&curr);
                    });
                }
            }
            corners = new_corners;
        }
        corners.iter().next().unwrap().clone()
    }

    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    //
    fn find_2026(&self) -> (usize, usize) {
        let corners = self
            .adj
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();

        let c0 = corners[0];
        let dist_c0 = self.distances(c0);

        let side = corners
            .iter()
            .filter(|&&id| id != c0)
            .map(|id| dist_c0[id])
            .min()
            .unwrap();

        let adjacent: Vec<_> = corners
            .iter()
            .filter(|&&id| id != c0 && dist_c0[&id] == side)
            .collect();

        assert_eq!(adjacent.len(), 2);

        let c1 = adjacent[0];
        let c2 = adjacent[1];

        let dist_c1 = self.distances(c1.clone());

        // d0 = row + col
        // d1 = N-1 - row + col
        // d0 + d1 = N-1 + 2 col
        // d0 -d1 = 1-N + 2 row
        //
        let grid_pos = |node: LightId| {
            let col = (dist_c0[&node] + dist_c1[&node] - side) / 2;

            let row = (dist_c0[&node] - dist_c1[&node] + side) / 2;
            (row, col)
        };

        let known = [
            (1, 47, 30),
            (2, 29, 59),
            (3, 56, 35)
        ];

        for swap in [false, true] {
            for sx in [-1i64, 1] {
                for sy in [-1i64, 1] {
                    let transform = |node: LightId| {
                        let (r, c) = grid_pos(node);
                        let nx = sx * (r as i64);
                        let ny = sy * (c as i64);

                        if swap {
                            return (ny, nx);
                        }
                        (nx, ny)
                    };

                    let (one_r, one_y) = transform(1);

                    let dr = 47 - one_r;
                    let dc = 30 - one_y;

                    let matches = known.iter().all(|&(id, r, c)| {
                        let (tx, ty) = transform(id);
                        dr == r - tx && dc == c - ty
                    });

                    if matches {
                        let (r, c) = transform(2026);

                        return (
                            (r + dr) as usize,
                            (c + dc) as usize,
                        );
                    }
                }
            }
        }
        panic!("no solution")
    }

    fn distances(&self, start: LightId) -> HashMap<LightId, i64> {
        let mut visited = HashSet::new();

        let mut distances = HashMap::new();

        let mut queue = VecDeque::new();
        queue.push_back((start, 0));
        visited.insert(start);

        while !queue.is_empty() {
            let q_len = queue.len();
            for _i in 0..q_len {
                let (curr, dist) = queue.pop_front().unwrap();
                distances.insert(curr, dist);
                let neighbours = self.adj.get(&curr).expect("missing node");
                for neighbour in neighbours {
                    if visited.contains(neighbour) {
                        continue;
                    }
                    queue.push_back((*neighbour, dist + 1));
                    visited.insert(*neighbour);
                }
            }
        }
        distances
    }
}

#[cfg(test)]
mod tests {
    use crate::Graph;

    #[test]
    fn test_centroid() {
        let mut graph = Graph::new();
        graph.insert(7, vec![8]);
        println!("{:?}", graph.adj);
        graph.insert(6, vec![8, 9]);
        println!("{:?}", graph.adj);

        graph.insert(1, vec![4, 6]);
        println!("{:?}", graph.adj);

        graph.insert(5, vec![7, 6, 2]);
        println!("{:?}", graph.adj);

        graph.insert(9, vec![2, 4]);
        println!("{:?}", graph.adj);

        graph.insert(3, vec![1]);
        println!("{:?}", graph.adj);

        graph.insert(8, vec![3]);
        println!("{:?}", graph.adj);

        assert_eq!(graph.centroid(), 6)
    }
}

fn main() {
    let file = File::open("src/day6/input.txt").expect("file not found");
    let reader = BufReader::new(file);
    let mut graph = Graph::new();
    for line in reader.lines() {
        match line {
            Ok(line) => {
                if line.trim().len() == 0 {
                    continue;
                }

                let splits: Vec<_> = line.split("-").collect();
                if splits.len() != 2 {
                    panic!("bad split: {}", line);
                }

                let from = splits[0].parse::<usize>().unwrap();
                let tos = splits[1]
                    .split(",")
                    .map(|v| v.parse::<usize>().unwrap())
                    .collect::<Vec<_>>();
                graph.insert(from, tos);
            }
            Err(err) => {
                panic!("error reading file: {}", err);
            }
        }
    }

    println!("{:?}", graph.find_2026());
}
