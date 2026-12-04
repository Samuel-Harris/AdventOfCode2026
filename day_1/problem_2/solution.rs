use std::collections::HashMap;
use std::fs::read_to_string;
use std::vec;

fn get_or_0(id_counts: &HashMap<String, u32>, key: &String) -> u32 {
    *id_counts.get(key).unwrap_or(&(0 as u32))
}

fn count(id_counts: &mut HashMap<String, u32>, buffer: &String, top_3: &mut Vec<String>) {
    let id_count_entry = id_counts.entry(buffer.to_string()).or_insert(0);
    *id_count_entry += 1;

    let new_value: u32 = *id_count_entry;

    if !top_3.contains(buffer) {
        if top_3[0] == "" {
            top_3[0] = buffer.to_string();
        } else if get_or_0(id_counts, &top_3[0]) < new_value {
            top_3[0] = buffer.to_string().clone()
        }
    }
    top_3.sort_by_key(|key| get_or_0(id_counts, key));

    println!(
        "buffer ({}), id_count_entry ({}), 3rd: {} ({}), 2nd: {} ({}), 1st: {} ({})\n",
        buffer,
        new_value,
        top_3[0],
        get_or_0(id_counts, &top_3[0]),
        top_3[1],
        get_or_0(id_counts, &top_3[1]),
        top_3[2],
        get_or_0(id_counts, &top_3[2])
    );
}

fn main() {
    let test_input: String = read_to_string("input.txt").unwrap();
    let mut id_counts: HashMap<String, u32> = HashMap::new();

    let mut top_3: Vec<String> = vec![String::from(""), String::from(""), String::from("")];

    let mut buffer: String = String::from("");
    for char in test_input.chars() {
        if char == '\n' {
            count(&mut id_counts, &buffer, &mut top_3);
            buffer = String::from("");
        } else {
            buffer.push(char);
        }
    }
    if buffer != "" {
        count(&mut id_counts, &buffer, &mut top_3);
    }

    let mut keys: Vec<String> = id_counts.keys().map(|val| val.clone()).collect();
    keys.sort_by_key(|key| get_or_0(&id_counts, key));

    let answer: u32 = keys[0].parse::<u32>().unwrap()
        * keys[1].parse::<u32>().unwrap()
        * keys[2].parse::<u32>().unwrap();
    println!("The answer is {}", answer);
}
