use std::cmp::Ordering;
use std::fs;

fn distance<T: Into<Vec<u8>>>(prog: T) -> u32 {
    let mut dist = 0;
    let mut curr = b'r';

    for b in prog.into() {
        dist += get_distance(curr, b);
        curr = b;
    }
    dist
}

fn index(ch: u8) -> u32 {
    match ch {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("should be one of roygbv"),
    }
}

fn get_distance(from: u8, to: u8) -> u32 {
    let fidx = index(from);
    let tidx = index(to);

    match fidx.cmp(&tidx) {
        Ordering::Equal => 6,
        Ordering::Less => tidx - fidx,
        Ordering::Greater => 6 - (fidx - tidx),
    }
}

#[cfg(test)]
mod test {
    use crate::distance;

    #[test]
    fn test_distance() {
        assert_eq!(distance("obbvb"), 16);
        assert_eq!(distance("roygbv"), 11);
        assert_eq!(distance("vbgyor"), 30);
        assert_eq!(distance("vvvvvv"), 35);
    }
}

fn main() {
    let contents = fs::read_to_string("src/day2/input.txt").expect("unable to read file");
    println!("distance calculated: {}", distance(contents.trim()));
}
