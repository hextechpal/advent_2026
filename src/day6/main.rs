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
                if splits.len() != 2{
                    panic!("bad split: {}", line);
                }

                let from = splits[0].parse::<usize>().unwrap();
                let tos = splits[1].split(",").map(|v| v.parse::<usize>().unwrap()).collect::<Vec<_>>();
                graph.insert(from, tos);
            }
            Err(err) => {
                panic!("error reading file: {}", err);
            }
        }
    }

    println!("{:?}", graph.centroid());
}
