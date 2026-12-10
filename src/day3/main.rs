use std::fs;

fn squares(grid: Vec<Vec<char>>) -> u32{
    let m = grid.len() as i64;
    let n = grid[0].len() as i64;

    let mut count = 0;

    let mut pairs : Vec<(i64, i64)> = Vec::new();
    for r in 0..m as usize{
        for c in 0..n as usize{
            if grid[r][c] != '#'{
                continue;
            }
            pairs.push((r as i64, c as i64));
        }
    }

    for i in 0..pairs.len(){
        for j in (i+1)..pairs.len(){
            let (x1,y1) = pairs[i];
            let (x2,y2) = pairs[j];

            let dx = x2 - x1;
            let dy = y2 - y1;

            let sx = x1 + x2;
            let sy = y1 + y2;

            if (sx - dy) % 2 != 0 || (sy + dx) % 2 != 0{
                continue;
            }

            let bx = (sx - dy) / 2;
            let by = (sy + dx) / 2;

            let ddx = (sx + dy) / 2;
            let ddy = (sy - dx) / 2;

            let valid = |x: i64, y: i64| -> bool{
                x >= 0 && x < m && y >= 0 && y < n && grid[x as usize][y as usize] == '#'
            };

            if valid(bx,by) && valid(ddx,ddy){
                count += 1;
            }
        }
    }
    count / 2
}

#[cfg(test)]
mod tests{
    use crate::squares;

    #[test]
    fn test_squares(){
        let grid = [
            ['#', '.', '.', '#', '.', '.', '#'].to_vec(),
            ['.', '.', '.', '.', '.', '.', '.'].to_vec(),
            ['.', '.', '.', '.', '.', '.', '.'].to_vec(),
            ['#', '.', '.', '#', '.', '.', '#'].to_vec(),
            ['.', '.', '.', '.', '.', '.', '.'].to_vec(),
            ['.', '.', '.', '.', '.', '.', '.'].to_vec(),
            ['#', '.', '.', '#', '.', '.', '#'].to_vec(),
        ].to_vec();
        assert_eq!(6, squares(grid));

        let grid = [
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
            ['#', '#', '#', '#', '#', '#', '#'].to_vec(),
        ].to_vec();

        assert_eq!(196, squares(grid));


        let grid = [
            ['.', '#', '.'].to_vec(),
            ['#', '.', '#'].to_vec(),
            ['.', '#', '.'].to_vec(),
        ].to_vec();
        assert_eq!(1, squares(grid));
    }
}
fn main() {
    let contents = fs::read_to_string("src/day3/input.txt").expect("read input file");
    let mut grid = Vec::new();

    for line in contents.split("\n") {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        grid.push(trimmed.chars().collect());
    }
    println!("{:?}", squares(grid));
}
