#![allow(unused)]

mod day01a; mod day01b;
mod day02a; mod day02b;
mod day03a; mod day03b;
mod day04a; mod day04b;
mod day05a; mod day05b;
mod day06a; mod day06b;
mod day07a; mod day07b;
mod day08a; mod day08b;
mod day09a; mod day09b;
mod day10a; mod day10b;
mod day11a; mod day11b;
mod day12a; mod day12b;
mod day13a; mod day13b;
mod day14a; mod day14b;
mod day15a; mod day15b;
mod day16a; mod day16b;
mod day17a; mod day17b;
mod day18a; mod day18b;
mod day19a; mod day19b;
mod day20a; mod day20b;
mod day21a; mod day21b;
mod day22a; mod day22b;
mod day23a; mod day23b;
mod day24a; mod day24b;
mod day25a; mod day25b;

use std::env;
use std::fs;

fn main() {
    let arg = env::args().nth(1)
        .expect("Usage: cargo run <day>[a|b]");

    // split "1a", "day01b", "01"
    let arg = arg.trim_start_matches("day");

    let (day_str, part) = match arg.chars().last() {
        Some('a') | Some('b') => (&arg[..arg.len() - 1], Some(arg.chars().last().unwrap())),
        _ => (arg, None),
    };

    let day: usize = day_str.parse().expect("Invalid day");

    let input: String = match fs::read_to_string(format!("data/day{:02}.dat", day)) {
        Ok(input) => input,
        Err(_) => {eprintln!("Data file for day {} does not exist", day); return},
    };


    let days: &[(fn(String), fn(String))] = &[
        (day01a::main, day01b::main),
        (day02a::main, day02b::main),
        (day03a::main, day03b::main),
        (day04a::main, day04b::main),
        (day05a::main, day05b::main),
        (day06a::main, day06b::main),
        (day07a::main, day07b::main),
        (day08a::main, day08b::main),
        (day09a::main, day09b::main),
        (day10a::main, day10b::main),
        (day11a::main, day11b::main),
        (day12a::main, day12b::main),
        (day13a::main, day13b::main),
        (day14a::main, day14b::main),
        (day15a::main, day15b::main),
        (day16a::main, day16b::main),
        (day17a::main, day17b::main),
        (day18a::main, day18b::main),
        (day19a::main, day19b::main),
        (day20a::main, day20b::main),
        (day21a::main, day21b::main),
        (day22a::main, day22b::main),
        (day23a::main, day23b::main),
        (day24a::main, day24b::main),
        (day25a::main, day25b::main),
    ];


    let (part_a, part_b) = days[day - 1];

    match part {
        Some('a') => {
            println!("\nRunning day {}a", day);
            println!("{}", "=".repeat(14));
            part_a(input);
        }
        Some('b') => {
            println!("\nRunning day {}b", day);
            println!("{}", "=".repeat(14));
            part_b(input);
        }
        None => {
            println!("\nRunning day {}a", day);
            println!("{}", "=".repeat(14));
            part_a(input.clone());

            println!("\nRunning day {}b", day);
            println!("{}", "=".repeat(14));
            part_b(input.clone());
        }
        Some(_) => {
            eprintln!("Invalid part: use 'a' or 'b'");
        }
    }
}
