use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Leaf(i32, i32),
    Between(String, String),
    Distanced(String, i32, i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    id: String,
    op: Op,
}

impl Node {
    fn evaluate(&self, deps: &HashMap<String, Node>) -> (i32, i32) {
        match self.op.clone() {
            Op::Leaf(x, y) => (x, y),
            Op::Between(l, r) => {
                let left = deps.get(&l).unwrap();
                let right = deps.get(&r).unwrap();

                let (lx, ly) = left.evaluate(deps);
                let (rx, ry) = right.evaluate(deps);

                ((lx + rx) / 2, (ly + ry) / 2)
            }
            Op::Distanced(l, x, y) => {
                let left = deps.get(&l).unwrap();
                let (px, py) = left.evaluate(deps);
                (px + x, py + y)
            }
        }
    }
}

#[derive(Debug)]
struct NodeParseError {}

impl FromStr for Node {
    type Err = NodeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("is at") {
            let words = s.split(" ").collect::<Vec<&str>>();
            assert_eq!(words.len(), 4);
            let id = words[0].to_string();
            let loc = words[3]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            assert_eq!(loc.len(), 2);
            Ok(Node {
                id,
                op: Op::Leaf(loc[0], loc[1]),
            })
        } else if s.contains("is") && s.contains("from") {
            let words = s.split(" ").collect::<Vec<&str>>();
            assert_eq!(words.len(), 5);
            let id = words[0].to_string();
            let loc = words[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            assert_eq!(loc.len(), 2);
            let from = words[4].to_string();
            Ok(Node {
                id,
                op: Op::Distanced(from, loc[0], loc[1]),
            })
        } else if s.contains("is between") {
            let words = s.split(" ").collect::<Vec<&str>>();
            assert_eq!(words.len(), 6);
            let id = words[0].to_string();
            let left = words[3].to_string();
            let right = words[5].to_string();
            Ok(Node {
                id,
                op: Op::Between(left, right),
            })
        } else {
            Err(NodeParseError {})
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Node, Op};
    use std::collections::HashMap;
    use std::str::FromStr;

    #[test]
    fn test_parse() {
        let cases = vec![
            (
                "A is at 10606,13707",
                Node {
                    id: "A".to_string(),
                    op: Op::Leaf(10606, 13707),
                },
            ),
            (
                "B is +17,-161 from A",
                Node {
                    id: "B".to_string(),
                    op: Op::Distanced("A".to_string(), 17, -161),
                },
            ),
            (
                "D is between E and B",
                Node {
                    id: "D".to_string(),
                    op: Op::Between("E".to_string(), "B".to_string()),
                },
            ),
        ];

        for (s, ex) in cases {
            assert_eq!(Node::from_str(&s).unwrap(), ex);
        }
    }

    #[test]
    fn test_evaluate() {
        let instructions = vec![
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ];

        let nodes = instructions
            .iter()
            .filter_map(|&s| Node::from_str(s).ok())
            .map(|n| (n.id.clone(), n))
            .collect::<HashMap<_, _>>();
        let start = nodes.get("SHOVEL").unwrap();

        assert_eq!(start.evaluate(&nodes), (10185, 13797))

    }
}

fn main() {
    let file = File::open("src/day7/input.txt").expect("file not found");
    let reader = BufReader::new(file);

    let nodes: HashMap<String, Node> = reader
        .lines()
        .filter_map(|l| l.ok())
        .filter_map(|l| Node::from_str(&l).ok())
        .map(|n| (n.id.clone(), n))
        .collect();

    let start = nodes.get("SHOVEL").unwrap();
    let (x, y) = start.evaluate(&nodes);

    println!("x={}, y={}", x, y);
}
