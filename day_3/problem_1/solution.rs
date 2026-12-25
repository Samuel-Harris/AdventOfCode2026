use std::env;
use std::fs::read_to_string;

fn find_square(grid: &Vec<Vec<bool>>, i_1: usize, i_2: usize, j: usize) -> bool {
    let diff = i_2 - i_1;
    if j < diff {
        return false;
    }
    let j_2 = j - diff;
    grid[j_2][i_1] && grid[j_2][i_2]
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test_input: String = read_to_string(&args[1]).unwrap();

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
                let j: usize = col_length - 1;
                grid[j].push(true);

                let row_length = grid[j].len();

                if col_length > 0 && row_length > 0 {
                    for i in 0..(row_length - 1) {
                        if grid[j][i] && find_square(&grid, i, row_length - 1, j) {
                            answer += 1;
                        }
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
