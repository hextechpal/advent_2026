use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

struct Element{
    frequency: i32,
    value: u32
}
fn main() {
    let mut num_count = HashMap::new();
    let file = File::open("src/day1/input.txt").expect("file not found");

    for line in BufReader::new(file).lines() {
        let number: u32 = line.unwrap().parse().unwrap();
        *num_count.entry(number).or_insert(0) += 1;
    }

    let mut elements: Vec<_> = num_count
        .into_iter()
        .map(|(k, v)| Element { frequency: v, value: k })
        .collect();

    elements.sort_by(|a, b| {
        match a.frequency.cmp(&b.frequency) {
            Ordering::Equal => b.value.cmp(&a.value),
            x => x
        }
    });
    let ans: u32 = elements
        .into_iter()
        .take(3)
        .map(|el| {
            println!("{} -> {}", el.frequency, el.value);
            el.value
        })
        .product();
    println!("{}", ans);
}
