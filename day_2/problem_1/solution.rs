use std::collections::HashMap;
use std::env;
use std::fs::read_to_string;

fn main() {
    let args: Vec<String> = env::args().collect();
    let test_input: String = read_to_string(&args[1]).unwrap();

    let waypoint_positions: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    // Repeating waypoint pattern: roygbv

    let mut answer: i32 = 0;
    let mut pos: i32 = 0;

    for c in test_input.chars() {
        let mut diff = waypoint_positions.get(&c).unwrap() - pos;

        if diff == 0 {
            answer += 6;
        } else {
            if diff < 0 {
                diff += 6;
                println!("Diff {}\n", diff);
            }
            answer += diff;
            pos = (pos + diff) % 6;
        }

        println!(
            "Answer {}, instruction {}, pos {}, diff {}",
            answer, c, pos, diff
        );
    }

    println!("The answer is {}", answer);
}
