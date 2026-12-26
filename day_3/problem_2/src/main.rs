use std::env;
use std::fs::read_to_string;
extern crate itertools;
use itertools::iproduct;

fn find_square(grid: &Vec<Vec<bool>>, i_1: usize, i_2: usize, j_1: usize, j_2: usize) -> bool {
    let i_diff = i_2 - i_1;
    let j_diff = j_2 - j_1;
    let max_i = grid[0].len() - 1;
    if i_2 + j_diff > max_i || j_1 < i_diff || i_1 == i_2 {
        return false;
    }
    grid[j_1 - i_diff][i_1 + j_diff] && grid[j_2 - i_diff][i_2 + j_diff]
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test_input: String = read_to_string(format!("inputs/{}", &args[1])).unwrap();

    let mut grid: Vec<Vec<bool>> = Vec::new();
    let mut new_line: bool = true;
    let mut answer = 0;
    for c in test_input.chars() {
        if new_line {
            grid.push(Vec::new());
            new_line = false;
        }

        let col_length = grid.len();

        match c {
            '#' => {
                let j_2: usize = col_length - 1;
                grid[j_2].push(true);

                let row_length = grid[j_2].len();
                let i_2 = row_length - 1;

                for (j_1, i_1) in iproduct!(0..col_length, 0..row_length) {
                    if grid[j_1][i_1] && find_square(&grid, i_1, i_2, j_1, j_2) {
                        answer += 1;
                    }
                }
            }
            '\n' => new_line = true,
            _ => {
                let row: &mut Vec<bool> = &mut grid[col_length - 1];
                row.push(false);
            }
        }
    }

    for row in grid.iter() {
        for cell in row.iter() {
            if *cell {
                print!("{}", '#');
            } else {
                print!("{}", '.');
            }
        }
        println!()
    }

    println!("The answer is {}", answer);
}
