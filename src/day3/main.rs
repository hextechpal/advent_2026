use std::fs;

fn squares(grid: Vec<Vec<char>>) -> u32{
    let m = grid.len();
    let n = grid[0].len();

    let mut count = 0;
    for r in 0..m{
        for c1 in 0..n{
            if grid[r][c1] != '#'{
                continue;
            }

            for c2 in (c1 + 1)..n{
                if grid[r][c2] != '#'{
                    continue;
                }

                let d = c2 - c1;
                let r2 = r + d;

                if r2 < m && grid[r2][c2] == '#' && grid[r2][c1] == '#'{
                    count += 1;
                }
            }
        }
    }
    count
}
fn main() {
    let contents = fs::read_to_string("src/day3/input.txt").expect("read input file");
    let mut grid = Vec::new();

    for line in contents.split("\n") {
        if line.trim().is_empty() {
            continue;
        }
        grid.push(line.chars().collect());
    }
    // let grid = [
    //     ['#', '.', '#', '.', '#'].to_vec(),
    //     ['.', '.', '.', '.', '.'].to_vec(),
    //     ['#', '.', '#', '.', '#'].to_vec(),
    //     ['.', '.', '.', '.', '.'].to_vec(),
    //     ['#', '.', '#', '.', '#'].to_vec(),
    // ].to_vec();

    println!("{:?}", squares(grid));
}
