use std::collections::{HashSet, VecDeque};
use std::fmt::Formatter;
use std::str::FromStr;
use std::{fmt, fs};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Numeric(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Bksp,
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Button::Numeric(n) => {
                write!(f, "[{}]", n)
            }
            Button::Multiply(n) => {
                write!(f, "[*{}]", n)
            }
            Button::Divide(n) => {
                write!(f, "[/{}]", n)
            }
            Button::Replace(fr, to) => {
                write!(f, "[{}->{}]", fr, to)
            }
            Button::Octal => {
                write!(f, "[oct]")
            }
            Button::Bksp => {
                write!(f, "[bksp]")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
struct ButtonPaseError {
    message: String,
}

impl<T: AsRef<str>> From<T> for ButtonPaseError {
    fn from(error: T) -> ButtonPaseError {
        ButtonPaseError {
            message: error.as_ref().to_string(),
        }
    }
}

impl FromStr for Button {
    type Err = ButtonPaseError;
    fn from_str(str: &str) -> Result<Self, Self::Err> {
        let str = str.trim();
        let str_len = str.len();
        let chars: Vec<char> = str.chars().collect();
        if str_len < 3 || chars[0] != '[' || chars[chars.len() - 1] != ']' {
            return Err(ButtonPaseError::from("malformed string length < 3"));
        }

        let value = &str[1..(str_len - 1)];
        if value == "oct" {
            Ok(Button::Octal)
        } else if value == "bksp" {
            Ok(Button::Bksp)
        } else if value.contains("->") {
            let from = chars[1].to_digit(10).unwrap() as i32;
            let to = chars[chars.len() - 2].to_digit(10).unwrap() as i32;
            Ok(Button::Replace(from, to))
        } else if value.starts_with("*") {
            match &value[1..].parse::<i32>() {
                Ok(num) => Ok(Button::Multiply(*num)),
                Err(_) => Err(ButtonPaseError::from(format!("malformed str {}", value))),
            }
        } else if value.starts_with("/") {
            match &value[1..].parse::<i32>() {
                Ok(num) => Ok(Button::Divide(*num)),
                Err(_) => Err(ButtonPaseError::from("malformed number for divide")),
            }
        } else {
            match value.parse::<i32>() {
                Ok(n) => Ok(Button::Numeric(n)),
                Err(_) => Err(ButtonPaseError::from(format!(
                    "malformed number: {}",
                    value
                ))),
            }
        }
    }
}
impl Button {
    fn press(&self, init: i32) -> i32 {
        match self {
            Button::Numeric(num) => 10 * init + *num,
            Button::Multiply(num) => *num * init,
            Button::Divide(num) => init / *num,
            Button::Replace(from, to) => {
                let replaced = init.to_string().replace(&from.to_string(), &to.to_string());
                replaced.parse::<i32>().unwrap()
            }
            Button::Octal => {
                let octal = format!("{init:o}");
                octal.parse::<i32>().unwrap()
            }
            Button::Bksp => init / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Button, Generator, ReachabilityChecker};
    use std::str::FromStr;

    #[test]
    fn test_parse() {
        let cases = vec![
            ("[9]", Button::Numeric(9)),
            ("[123]", Button::Numeric(123)),
            ("[oct]", Button::Octal),
            ("[bksp]", Button::Bksp),
            ("[*12]", Button::Multiply(12)),
            ("[/12]", Button::Divide(12)),
            ("[3->5]", Button::Replace(3, 5)),
        ];

        for case in cases {
            let button = Button::from_str(case.0);
            match button {
                Err(err) => {
                    println!("{:?}", err);
                    assert!(false);
                }
                Ok(button) => {
                    assert_eq!(case.1, button);
                }
            };
        }
    }

    #[test]
    fn test_press() {
        let cases = vec![
            (123, 173, Button::Octal),
            (173, 255, Button::Octal),
            (0, 3, Button::Numeric(3)),
            (3, 33, Button::Numeric(3)),
            (0, 0, Button::Multiply(11)),
            (123, 1353, Button::Multiply(11)),
            (118, 16, Button::Divide(7)),
            (16, 2, Button::Divide(7)),
            (101, 808, Button::Replace(1, 8)),
            (100, 800, Button::Replace(1, 8)),
            (0, 8, Button::Replace(0, 8)),
            (26, 2, Button::Bksp),
            (2, 0, Button::Bksp),
        ];

        for (init, expected, button) in cases {
            assert_eq!(expected, button.press(init));
        }
    }

    #[test]
    fn test_press_sequence() {
        let cases = vec![
            (0, 9, Button::Numeric(9)),
            (9, 81, Button::Multiply(9)),
            (81, 89, Button::Replace(1, 9)),
        ];

        for (idx, &(init, expected, button)) in cases.iter().enumerate() {
            assert_eq!(expected, button.press(init), "idx {}", idx);
        }
    }

    #[test]
    fn test_generate_total() {
        let buttons = vec![
            Button::Numeric(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Bksp,
        ];

        let generator = Generator::new(3, buttons);
        assert_eq!(generator.generate_total(), 4268);
    }

    #[test]
    fn test_sum_reachable() {
        let buttons = vec![
            Button::Numeric(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Bksp,
        ];

        let mut checker = ReachabilityChecker::new(buttons);
        assert_eq!(checker.get_sum(), 35332647);
    }
}

struct Generator {
    buttons: Vec<Button>,
    limit: usize,
}

impl Generator {
    fn new(limit: usize, buttons: Vec<Button>) -> Self {
        Generator { buttons, limit }
    }

    fn generate_subsets(&self) -> Vec<Vec<usize>> {
        let n = self.buttons.len();
        let mut subsets: Vec<Vec<usize>> = vec![];
        for k in 0..=self.limit {
            subsets.extend(gen_all(n, k));
        }
        subsets
    }

    fn generate_total(&self) -> i32 {
        let mut set = HashSet::new();
        for subset in self.generate_subsets() {
            // println!("{:?}", subset);
            let mut init = 0;
            let mut dbg = "".to_string();
            for idx in subset.iter() {
                let btn = self.buttons[*idx];
                init = btn.press(init);
                dbg.push_str(&btn.to_string());
            }
            if set.insert(init) {
                println!("{}: {}", init, dbg);
            }
        }
        set.iter().sum()
    }
}

fn gen_all(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut all = vec![];
    fn gene(n: usize, k: usize, mut curr: Vec<usize>, all: &mut Vec<Vec<usize>>) {
        if curr.len() == k {
            all.push(curr.clone());
            return;
        }

        for i in 0..n {
            curr.push(i);
            gene(n, k, curr.clone(), all);
            curr.pop();
        }
    }
    gene(n, k, vec![], &mut all);
    all
}


struct ReachabilityChecker{
    reachable: HashSet<i32>,
    buttons: Vec<Button>,
}

impl ReachabilityChecker {
    fn new(buttons: Vec<Button>) -> Self {
        ReachabilityChecker{
            reachable: HashSet::new(),
            buttons,
        }
    }

    fn get_sum(&mut self) -> i32 {
        let mut sum = 0;
        for i in 0..10000{
            if self.reachable.contains(&i) || self.is_reachable(i){
                sum += i;
            }
        }
        sum
    }

    fn is_reachable(&mut self, target: i32) -> bool {
        let mut visited = HashSet::new();
        visited.insert(0);
        let mut queue = VecDeque::new();
        queue.push_back(0);

        while queue.len() > 0 {
            let current = queue.pop_front().unwrap();
            if current == target {
                self.reachable.insert(current);
                return true;
            }


            for button in &self.buttons {
                let next = button.press(current);

                if next >= 10000{
                    continue;
                }

                if visited.contains(&next) {
                    continue;
                }
                self.reachable.insert(next);
                visited.insert(next);
                queue.push_back(next);
            }
        }
        false
    }
}



fn main() {
    let contents = fs::read_to_string("src/day5/input.txt").expect("Failed to read file");
    let mut buttons: Vec<Button> = vec![];
    for line in contents.split(" ") {
        if line.trim() == "" {
            continue;
        }
        println!("{}", line);
        match Button::from_str(line) {
            Err(err) => {
                panic!("{}", format!("{:?} for {}", err, line));
            }
            Ok(button) => {
                buttons.push(button);
            }
        }
    }
    let mut rc = ReachabilityChecker::new(buttons);
    println!("{:?}", rc.get_sum());
}
