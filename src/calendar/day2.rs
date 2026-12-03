use core::panic;
use std::{collections::HashMap, fs};

pub fn run_day2() {

    let input_path = ".\\input\\2.txt";
    println!("Reading file {}", input_path);

    let raw_input = fs::read_to_string(input_path).expect("Error in reading file");

    // Model the path and distance as numbers
    // roygbvroygbv
    // 012345012345012345012345012345012345

    // case
    //     (dest = origin) = 0, dist = 6 //max
    //     (dest > origin) = dest - origin
    //     (dest < origin) = dest + 6 - origin

    let input: Vec<usize> = raw_input
            .trim_end()
            .chars()
            .map(|x|
                match x {
                    'r' => 0,
                    'o' => 1,
                    'y' => 2,
                    'g' => 3,
                    'b' => 4,
                    'v' => 5,
                    _ => panic!("Fundamental Error. Not Possible.") ,
                }
            )
            .collect();

    println!("Part1 Total Distance: {}", calculate_distance(input.clone()));
    println!("Part2 Total Distance: {}", calculate_distance(rearrange(input)));
}

fn calculate_distance(input: Vec<usize>) -> usize {
    let mut distance = 0;
    let mut current_pos = 0;
    for instr_waypoint in input {
        if instr_waypoint == current_pos {
            distance += 6;
        } else if instr_waypoint > current_pos {
            distance += instr_waypoint - current_pos
        } else { // instr_waypoint < current_pos
            distance += instr_waypoint + 6 - current_pos
        }
        current_pos = instr_waypoint
    }
    distance
}

// Since a path section is a fixed 'roygbv', the longest instruction would be to itself (dist=6).
//      1. when a letter runs out, it moves to the next farthest
//      2. We always start at 'r', this means the ordering of letters is fixed
fn rearrange(input: Vec<usize>) -> Vec<usize> {
    let mut tally: HashMap<usize, usize>= HashMap::new();

    for instr in input {
        tally.entry(instr).and_modify(|count| *count+=1).or_insert(1);
    }

    let write_order = vec![0usize,5,4,3,2,1];

    let mut rearranged: Vec<usize> = Vec::new();

    for waypoint in write_order {
        if let Some(count) = tally.get(&waypoint) {
            for _ in 0..*count {
                rearranged.push(waypoint);
            }
        }
    }

    rearranged
}