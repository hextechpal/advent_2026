// Connection directions
// You can do the bit arithmetic like

use std::fs;

// | can connect up and down so | -> UP | DOWN
// and also wether | can connect in a particular direction (UP | DOWN) & UP
const PIPEH: u8 = 1;
const PIPEV: u8 = 2;
const F: u8 = 4;
const J: u8 = 8;
const L: u8 = 16;
const SEVEN: u8 = 32;
const ALL: u8 = 0b111111;

const ALL_SHAPES: [u8; 6] = [PIPEH, PIPEV, J, L, SEVEN, F];

// Shapes and mappings
const LEFT: (isize, isize) = (0, -1);
const RIGHT: (isize, isize) = (0, 1);
const UP: (isize, isize) = (-1, 0);
const DOWN: (isize, isize) = (1, 0);

const UP_CONN: u8 = PIPEV | J | L;
const DOWN_CONN: u8 = PIPEV | SEVEN | F;
const LEFT_CONN: u8 = PIPEH | J | SEVEN;
const RIGHT_CONN: u8 = PIPEH | F | L;

const DIRS: [((isize, isize), u8, u8); 4] = [
    (LEFT, LEFT_CONN, RIGHT_CONN),
    (RIGHT, RIGHT_CONN, LEFT_CONN),
    (UP, UP_CONN, DOWN_CONN),
    (DOWN, DOWN_CONN, UP_CONN),
];

fn calculate_cost(grid: &mut Vec<Vec<char>>) -> i64 {
    solve(grid);
    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;

    let mut cost = 0;
    for r in 0..rows {
        for c in 0..cols {
            let pos_factor = |r: i64, c: i64| -> i64 { 1 + r + (1000 * c) };
            let ch = grid[r as usize][c as usize];
            match ch {
                'L' => cost += 11 * pos_factor(r, c),
                'J' => cost += 13 * pos_factor(r, c),
                '-' => cost += 3 * pos_factor(r, c),
                '|' => cost += 2 * pos_factor(r, c),
                '7' => cost += 7 * pos_factor(r, c),
                'F' => cost += 5 * pos_factor(r, c),
                _ => {}
            };
        }
    }
    cost
}

fn solve(grid: &mut Vec<Vec<char>>) {
    let rows = grid.len();
    let cols = grid[0].len();

    // Each cell stores a bitmask of possible shapes.
    let mut possible_shapes = vec![0u8; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            let ch = grid[r][c];

            possible_shapes[r * cols + c] = match ch {
                '#' => 0,
                '.' => ALL,
                'L' => L,
                'J' => J,
                '-' => PIPEH,
                '|' => PIPEV,
                '7' => SEVEN,
                'F' => F,
                _ => unreachable!(),
            };
        }
    }

    // We now process the cells and till we have a change and if we do not have change
    // that means we have discovered all that we could have
    loop {
        let mut next_possible_shapes = possible_shapes.clone();
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == '#' {
                    continue;
                }
                let idx = r * cols + c;
                let mut possible_shape = possible_shapes[idx];
                for ((dr, dc), curr_conn, reverse_conn) in DIRS.iter() {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    // eliminate all shapes with up direction
                    if nr < 0
                        || nr >= rows as isize
                        || nc < 0
                        || nc >= cols as isize
                        || grid[nr as usize][nc as usize] == '#'
                    {
                        possible_shape = possible_shape & !curr_conn;
                        continue;
                    }

                    let neighbor_possible_shape = possible_shapes[nr as usize * cols + nc as usize];

                    let can_connect = neighbor_possible_shape & reverse_conn != 0;
                    let can_not_connect = neighbor_possible_shape & (ALL & !reverse_conn) != 0;

                    match (can_connect, can_not_connect) {
                        (true, false) => {
                            // we must connect
                            possible_shape = possible_shape & curr_conn;
                        }
                        (false, true) => {
                            // we must not connect
                            possible_shape = possible_shape & !curr_conn;
                        }
                        _ => {}
                    };
                }
                next_possible_shapes[idx] = possible_shape;
            }
        }

        if next_possible_shapes == possible_shapes {
            break;
        }

        possible_shapes = next_possible_shapes
    }

    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            let domain = possible_shapes[idx];

            if grid[r][c] == '#' {
                continue;
            }

            grid[r][c] = match domain {
                PIPEH => '-',
                PIPEV => '|',
                F => 'F',
                J => 'J',
                L => 'L',
                SEVEN => '7',
                _ => '.',
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{calculate_cost, s_to_grid, solve};

    #[test]
    fn test_fill_grid() {
        let mut grid = vec![
            vec!['.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', '.', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '#', '.', '.'],
        ];

        let expected = vec![
            vec!['F', '-', '7', '#', 'F', '7'],
            vec!['L', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', 'J', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['F', '.', '.', '.', '.', '.'],
            vec!['L', '-', 'J', '#', 'L', 'J'],
        ];

        solve(&mut grid);
        assert_eq!(grid, expected);


    }

    #[test]
    fn test_solve() {


        let s = "\
    ..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let mut grid: Vec<Vec<char>> = s_to_grid(s);

        let expected = "\
        F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        solve(&mut grid);
        assert_eq!(grid, s_to_grid(expected));
        assert_eq!(calculate_cost(&mut grid), 1853455);
    }
}

fn s_to_grid(s: &str) -> Vec<Vec<char>> {
    s.lines()
        .map(|line| line.trim().chars().collect())
        .filter(|line: &Vec<char>| !line.is_empty())
        .collect()
}

fn main() {
    let input = fs::read_to_string("src/day9/input.txt").expect("Unable to read file");
    println!("{}", calculate_cost(&mut s_to_grid(input.as_str())));

}
