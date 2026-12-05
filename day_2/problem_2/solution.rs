use std::collections::HashMap;
use std::env;
use std::fs::read_to_string;

fn calculate_distance(
    waypoint_positions: &HashMap<char, i32>,
    instruction: &char,
    old_pos: i32,
) -> (i32, i32) {
    let new_pos = waypoint_positions.get(&instruction).unwrap();
    let mut diff = new_pos - old_pos;

    if diff == 0 {
        (6, *new_pos)
    } else {
        if diff < 0 {
            diff += 6;
        }
        (diff, *new_pos)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test_input: String = read_to_string(&args[1]).unwrap();

    let waypoint_positions: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    // Repeating waypoint pattern: roygbv

    let mut instructions: HashMap<char, i32> = HashMap::new();
    for c in test_input.chars() {
        let instruction_count_entry = instructions.entry(c).or_insert(0);
        *instruction_count_entry += 1;
    }

    let mut answer = 0;
    let mut last_pos = 0;
    for _ in 0..test_input.len() {
        let mut best_distance: i32 = 0;
        let mut best_pos: i32 = -1;
        let mut best_instruction: char = 'X';
        for (instruction, count) in &instructions {
            if *count > 0 {
                let (distance, new_pos) =
                    calculate_distance(&waypoint_positions, instruction, last_pos);
                if distance > best_distance {
                    best_distance = distance;
                    best_pos = new_pos;
                    best_instruction = *instruction;
                }
            }
        }

        answer += best_distance;
        last_pos = best_pos;
        let instruction_count_entry = instructions.entry(best_instruction).or_insert(0);
        *instruction_count_entry -= 1;
    }

    println!("The answer is {}", answer);
}
