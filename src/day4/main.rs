use std::fs::File;
use std::io::{BufRead, BufReader};

const WILDCARD: u8 = b'?';
fn calculate_cost(barcode: impl AsRef<[u8]>) -> usize {
    let chars = barcode.as_ref();
    let chars_len = chars.len();

    for p in 1..=chars_len {
        let mut pattern = vec![None; p];
        let mut valid = true;
        for (i, &ch) in chars.iter().enumerate() {
            if ch == WILDCARD {
                continue;
            }

            let slot = &mut pattern[i % p];
            match slot {
                None => {
                    *slot = Some(ch);
                }
                Some(ex) if *ex == ch => {},
                Some(_) => {
                    valid = false;
                    break;
                }

            }
        }
        if valid {
            return p;
        }
    }
    chars_len
}


#[cfg(test)]
mod tests {
    use crate::calculate_cost;

    #[test]
    fn test_calculate_cost() {
        assert_eq!(3, calculate_cost("rgbrgbrgbr"));
        assert_eq!(2, calculate_cost("?rv"));
        assert_eq!(5, calculate_cost("o??v???y")); // ovyvo
        assert_eq!(4, calculate_cost("??bg?v??"));
        assert_eq!(1, calculate_cost("??b?????"));
        assert_eq!(1, calculate_cost("???"));
    }
}
fn main() {
    let file = File::open("src/day4/input.txt").unwrap();
    let buf_reader = BufReader::new(file);
    let barcode = buf_reader.lines().map(|l| l.unwrap()).fold(String::new(), |acc, l| acc + l.as_str());
    println!("Part 1: {}", calculate_cost(barcode.as_str()));
}
