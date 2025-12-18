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
mod day26;
mod day27;
mod day28;
mod day29;
mod day30;

use std::env;

fn main() {
    let arg = env::args().nth(1)
        .expect("Usage: cargo run <day>");

    let day = arg.trim_start_matches("day");

    let message: String = format!("Running day {}", day);

    println!("{}", message);
    println!("{}", "=".repeat(message.len()));


    match day {
        "1" | "01" => day01::main(),
        "2" | "02" => day02::main(),
        "3" | "03" => day03::main(),
        "4" | "04" => day04::main(),
        "5" | "05" => day05::main(),
        "6" | "06" => day06::main(),
        "7" | "07" => day07::main(),
        "8" | "08" => day08::main(),
        "9" | "09" => day09::main(),
        "10" => day10::main(),
        "11" => day11::main(),
        "12" => day12::main(),
        "13" => day13::main(),
        "14" => day14::main(),
        "15" => day15::main(),
        "16" => day16::main(),
        "17" => day17::main(),
        "18" => day18::main(),
        "19" => day19::main(),
        "20" => day20::main(),
        "21" => day21::main(),
        "22" => day22::main(),
        "23" => day23::main(),
        "24" => day24::main(),
        "25" => day25::main(),
        "26" => day26::main(),
        "27" => day27::main(),
        "28" => day28::main(),
        "29" => day29::main(),
        "30" => day30::main(),
        _ => {
            eprintln!("Day {} does not exist", arg);
        }
    }
}
