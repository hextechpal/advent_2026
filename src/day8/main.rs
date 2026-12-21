struct Solver {
    init: String,
    start_idx: usize,
    length: usize,
}

impl Solver {
    fn new(input: &str, start_idx: usize, length: usize) -> Solver {
        Self {
            init: input.to_string(),
            start_idx,
            length,
        }
    }

    fn pos_to_char(&self, idx: usize) -> char {
        let mut curr = idx;
        let init_len = self.init.len();
        loop {
            if curr < init_len {
                return self.init.chars().nth(curr).unwrap();
            }

            let mut step = 1;
            while curr >= init_len + (step * (step + 1)) / 2 {
                step += 1;
            }

            // chunk_len = (step * (step + 1)) / 2
            // total_len after step iters
            // total_len = init_len + (step * (step + 1)) / 2
            // start = init_len + step * ((step + 2)/ 2 - 1)
            // start = init_len + step * (step-1) / 2
            // rev_pos = step - 1 - (curr - start) + step - 1
            // as we reverse it the idx actually maps to
            //
            //

            let start = init_len + (step * (step - 1)) / 2;
            // println!("curr {}, step: {}, start: {}", curr, step, start);
            curr = start + step - curr - 1 + step - 1
        }
    }

    fn get_password(&self) -> String {
        let start = self.start_idx - 1;
        let end = self.start_idx + self.length - 1;
        (start..end)
            .into_iter()
            .map(|i| {
                let mapped_char = self.pos_to_char(i);
                // print!("{} -> {}", i, self.pos_to_char(i));
                mapped_char
            })
            .collect::<String>()
    }
}

#[cfg(test)]
mod tests {
    use crate::Solver;

    #[test]
    fn test_password() {
        let solver = Solver::new("nvwdmbkh", 100000000001240, 16);
        assert_eq!(solver.get_password(), "edebcaac".to_string());
    }
}

fn main() {
    println!("day8")
}
