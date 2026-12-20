use crate::Constraint::{Between, Distanced};
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

#[derive(Debug)]
struct ConstraintParseError {}
type Point = (i32, i32);
#[derive(Debug, PartialEq, Eq)]
enum Constraint {
    Distanced {
        point: String,
        reference: String,
        dx: i32,
        dy: i32,
    },

    Between {
        point: String,
        left: String,
        right: String,
    },
}

impl Constraint {
    fn evaluate(&self, known: &HashMap<String, Point>) -> Option<(String, Point)> {
        match self {
            Between { point, left, right } => {
                match (known.get(point), known.get(left), known.get(right)) {
                    (None, Some(&(lx, ly)), Some(&(rx, ry))) => {
                        Some((point.clone(), ((lx + rx) / 2, (ly + ry) / 2)))
                    }
                    (Some(&(px, py)), None, Some(&(rx, ry))) => {
                        Some((left.clone(), (2 * px - rx, 2 * py - ry)))
                    }
                    (Some(&(px, py)), Some(&(lx, ly)), None) => {
                        Some((right.clone(), (2 * px - lx, 2 * py - ly)))
                    }
                    _ => None,
                }
            }
            Distanced {
                point,
                reference,
                dx,
                dy,
            } => match (known.get(reference), known.get(point)) {
                (Some(&(x, y)), None) => Some((point.clone(), (*dx + x, *dy + y))),
                (None, Some(&(x, y))) => Some((reference.clone(), (x - (*dx), y - (*dy)))),
                _ => None,
            },
        }
    }
}

impl FromStr for Constraint {
    type Err = ConstraintParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("is") && s.contains("from") {
            let words = s.split(" ").collect::<Vec<&str>>();
            assert_eq!(words.len(), 5);
            let id = words[0].to_string();
            let loc = words[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            assert_eq!(loc.len(), 2);
            let from = words[4].to_string();
            Ok(Distanced {
                point: id,
                reference: from,
                dx: loc[0],
                dy: loc[1],
            })
        } else if s.contains("is between") {
            let words = s.split(" ").collect::<Vec<&str>>();
            assert_eq!(words.len(), 6);
            let id = words[0].to_string();
            let left = words[3].to_string();
            let right = words[5].to_string();
            Ok(Between {
                point: id,
                left,
                right,
            })
        } else {
            Err(ConstraintParseError {})
        }
    }
}

#[derive(Debug)]
struct Solver {
    constraints: Vec<Constraint>,
    dependants: HashMap<String, Vec<usize>>,
    known: HashMap<String, Point>,
    worklist: VecDeque<String>,
}

impl Solver {
    fn new(constraints: Vec<Constraint>, known: HashMap<String, Point>) -> Self {
        let mut dependants: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, constraint) in constraints.iter().enumerate() {
            match constraint {
                Distanced {
                    point, reference, ..
                } => {
                    dependants.entry(reference.clone()).or_default().push(idx);
                    dependants.entry(point.clone()).or_default().push(idx);
                }
                Between { point, left, right } => {
                    dependants.entry(point.clone()).or_default().push(idx);
                    dependants.entry(left.clone()).or_default().push(idx);
                    dependants.entry(right.clone()).or_default().push(idx);
                }
            }
        }

        let worklist = known.keys().cloned().collect::<VecDeque<String>>();

        Self {
            constraints,
            dependants,
            known,
            worklist,
        }
    }

    fn solve(&mut self, var: String) -> Option<Point> {
        println!("known length before solve: {}", self.known.len());
        while !self.worklist.is_empty() {
            let item = self.worklist.pop_front().unwrap();
            if let Some(dependents) = self.dependants.get(&item) {
                for dependent in dependents {
                    let constraint = &self.constraints[*dependent];
                    match constraint.evaluate(&self.known) {
                        Some((reference, point)) => {
                            println!("solved for {} with value {:?}", reference, point);
                            if reference == var{
                                return Some(point);
                            }
                            self.known.insert(reference.clone(), point);
                            self.worklist.push_back(reference.clone());
                        }
                        None => {}
                    }
                }
            }
        }
        println!("known length after solve: {}", self.known.len());
        panic!("should not happen")
    }
}

#[cfg(test)]
mod test {
    use crate::Constraint;
    use crate::Constraint::{Between, Distanced};
    use std::str::FromStr;

    #[test]
    fn test_parse() {
        let cases = vec![
            (
                "B is +17,-161 from A",
                Distanced {
                    point: "B".to_string(),
                    reference: "A".to_string(),
                    dx: 17,
                    dy: -161,
                },
            ),
            (
                "D is between E and B",
                Between {
                    point: "D".to_string(),
                    left: "E".to_string(),
                    right: "B".to_string(),
                },
            ),
        ];

        for (s, ex) in cases {
            assert_eq!(Constraint::from_str(&s).unwrap(), ex);
        }
    }
}

fn main() {
    let file = File::open("src/day7/input.txt").expect("file not found");
    let reader = BufReader::new(file);

    let mut known = HashMap::new();
    let mut constraints = Vec::new();
    for line in reader.lines() {
        match line {
            Ok(l) => {
                if l.contains("is at") {
                    let words = l.split_whitespace().collect::<Vec<&str>>();
                    assert_eq!(words.len(), 4);
                    let id = words[0].to_string();
                    let loc = words[3]
                        .split(",")
                        .map(|x| x.parse::<i32>().unwrap())
                        .collect::<Vec<i32>>();
                    assert_eq!(loc.len(), 2);
                    known.insert(id, (loc[0], loc[1]));
                    continue;
                }

                let constraint = Constraint::from_str(&l).unwrap();
                constraints.push(constraint);
            }
            Err(e) => panic!("error reading line: {}", e),
        }
    }

    let mut solver = Solver::new(constraints, known);
    if let Some((x, y)) = solver.solve("X".to_string()){
        println!("x={}, y={}", x, y);
    }else {
        println!("no solution");
    }

}
