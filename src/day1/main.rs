use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let mut num_count = HashMap::new();
    let file = File::open("src/day1/input.txt").expect("file not found");

    for line in BufReader::new(file).lines() {
        let number: u32 = line.unwrap().parse().unwrap();
        *num_count.entry(number).or_insert(0) += 1;
    }

    let heap : BinaryHeap<_> = num_count.into_iter().map(|(k, v)| (v, k) ).collect();

    let ans: u32 = heap.into_iter().take(3).map(|(_k, v)| v).product();
    println!("{}", ans);
}
