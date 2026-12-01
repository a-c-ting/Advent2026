use std::collections::HashMap;
use std::fs;
use std::cmp;

pub fn run_day1() {

    let input_path = ".\\input\\1.txt";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    let input: Vec<usize> = raw_input
            .split_whitespace()
            .map(|x| x.parse::<usize>().unwrap())
            .collect();

    let (answer1 , answer2) = get_gca_tts(input);
    println!(
        "Day 1\nMultiplied Value of Top 3: {}\nDay 2\nMultiplied Value of Bottom 3: {}\n",
        answer1, answer2
    );
}

fn process_inventory(input: Vec<usize>) -> Vec<(usize, usize)> {
    let mut inventory: HashMap<usize, usize> = HashMap::new();

    for id in input {
        inventory.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut sorted: Vec<(usize, usize)> = inventory.into_iter().collect();
    sorted.sort_by_key(
        |a| cmp::Reverse(a.1)
    );

    sorted
}

// Day 1 Part 1 & Part 2
// There is no instruction to what happenes if 10 IDs qualify for top/bottom 3.
// Assumption: is that the top/bottom 3 is fixed.
fn get_gca_tts(input: Vec<usize>) -> (usize, usize) {
    let mut multiplied_p1 = 1;
    let mut multiplied_p2 = 1;

    let mut sorted = process_inventory(input);

    // Part 1
    sorted.sort_by_key(
        |a| cmp::Reverse(a.1)
    );

    for (id, _) in sorted.clone().into_iter().take(3) {
        multiplied_p1 *= id
    }

    // Part 2
    sorted.sort_by_key(
        |a| a.1
    );
    for (id, _) in sorted.into_iter().take(3) {
        multiplied_p2 *= id
    }

    (multiplied_p1, multiplied_p2)
}

