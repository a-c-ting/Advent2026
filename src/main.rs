use std::env;
use std::time::Instant;

mod calendar;
use calendar::day1::*;
use calendar::day2::*;

fn main() {

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("\nPlease enter which day to execute.");
        return;
    }
    let target_day = args[1].parse::<i32>().unwrap();
    println!("Executing Day {:?}", target_day);

    let exec_timer = Instant::now();
    match target_day {
        1 => run_day1(),
        2 => run_day2(),
        _ => (),
    }

    println!("\nExecution Time: {:.2?}", exec_timer.elapsed());
}
