use std::fs;

fn distance<T: AsRef<[u8]>>(prog: T) -> u32 {
    let mut freq = [0u32; 6];
    for b in prog.as_ref() {
        freq[index(b)] += 1;
    }

    let mut rem: u32 = freq.iter().sum();
    let mut dist = 0;
    let mut curr = 0;

    while rem > 0 {
        dist += 6 * freq[curr];
        rem -= freq[curr];
        freq[curr] = 0;

        if rem == 0 {
            break;
        }

        let next = (0..6)
            .rev()
            .map(|i| (curr + i) % 6)
            .find(|&j| freq[j] > 0)
            .expect("no solution");

        dist += get_distance(curr, next);
        freq[next] -= 1;
        rem -= 1;
        curr = next
    }
    dist
}

fn index(ch: &u8) -> usize {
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

fn get_distance(from: usize, to: usize) -> u32 {
    let d = (to + 6 - from) % 6;
    if d == 0 { 6 } else { d as u32 }
}

#[cfg(test)]
mod test {
    use crate::distance;

    #[test]
    fn test_distance() {
        assert_eq!(distance("rybryb"), 32);
        assert_eq!(distance("vrvbvg"), 33);
        assert_eq!(distance("groovyyoyo"), 55);
        assert_eq!(distance("roygbvroygbvroygbv"), 103);
    }
}

fn main() {
    let contents = fs::read_to_string("src/day2/input.txt").expect("unable to read file");
    println!("distance calculated: {}", distance(contents.trim()));
}
