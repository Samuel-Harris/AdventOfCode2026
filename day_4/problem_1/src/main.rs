use std::env;
use std::fs::read_to_string;

fn split_line(line: &String, segment_length: u32) -> Vec<String> {
    let mut segments: Vec<String> = Vec::new();
    let mut buffer: String = "".to_string();
    for c in line.chars() {
        buffer.push(c);
        if buffer.len() as u32 >= segment_length {
            segments.push(buffer.clone());
            buffer.clear();
        }
    }
    segments.push(buffer.clone());
    segments
}

fn shortest_algorithm(line: &String) -> u32 {
    for algorithm_length in 1..line.len() {
        let segments = split_line(line, algorithm_length as u32);
        let mut algorithm: Vec<char> = Vec::new();
        for _ in 0..segments[0].len() {
            algorithm.push('?');
        }

        let mut valid_length = true;
        for segment in segments {
            for i in 0..segment.len() {
                let ith_char = segment.chars().nth(i).unwrap();
                if ith_char != '?' {
                    if algorithm[i] != '?' && ith_char != algorithm[i] {
                        valid_length = false;
                        break;
                    }
                    algorithm[i] = ith_char;
                }
            }
            if !valid_length {
                break;
            }
        }
        println!();
        if valid_length {
            return algorithm_length as u32;
        }
    }
    line.len() as u32
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let test_input: String = read_to_string(format!("inputs/{}", &args[1])).unwrap();

    let mut buffer: String = "".to_owned();
    let mut answer: u32 = 0;
    for c in test_input.chars() {
        if c == '\n' {
            answer += shortest_algorithm(&buffer);
            buffer.clear();
        } else {
            buffer.push_str(&c.to_string());
        }
    }
    answer += shortest_algorithm(&buffer);

    println!("The answer is {}", answer);
}
