#![allow(unused)]

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;
mod day18;
mod day19;
mod day20;
mod day21;
mod day22;
mod day23;
mod day24;
mod day25;

use std::env;
use std::fs;

fn main() {
    let arg = env::args().nth(1)
        .expect("Usage: cargo run <day>");

    let day = arg.trim_start_matches("day");




    let day: usize = day.parse().expect("Invalid day");

    if day > 25 || day < 1 {
        eprintln!("Day {} does not exist", day);
        return;
    }

    let data_file = format!("data/day{:02}.dat", day);
    let data = match fs::read_to_string(data_file) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Data file for day {} does not exist", day);
            return;
        }
    };

    let message: String = format!("Running day {}", day);
    println!("{}", message);
    println!("{}", "=".repeat(message.len()));


    match day {
        01 => day01::main(data),
        02 => day02::main(data),
        03 => day03::main(data),
        04 => day04::main(data),
        05 => day05::main(data),
        06 => day06::main(data),
        07 => day07::main(data),
        08 => day08::main(data),
        09 => day09::main(data),
        10 => day10::main(data),
        11 => day11::main(data),
        12 => day12::main(data),
        13 => day13::main(data),
        14 => day14::main(data),
        15 => day15::main(data),
        16 => day16::main(data),
        17 => day17::main(data),
        18 => day18::main(data),
        19 => day19::main(data),
        20 => day20::main(data),
        21 => day21::main(data),
        22 => day22::main(data),
        23 => day23::main(data),
        24 => day24::main(data),
        25 => day25::main(data),
        __ => {
            eprintln!("Day {} does not exist", arg);
        }
    }
}
