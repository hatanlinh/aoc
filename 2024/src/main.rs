use std::env;
use std::fs::OpenOptions;
use std::io::BufReader;

use aoc_2024::problems::*;

fn help(prog: &str) {
    println!("Usage: {} <day> <part>", prog);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("Invalid number of arguments!");
        return help(&args[0]);
    }

    let day = args[1]
        .parse::<i32>()
        .unwrap_or_else(|_| panic!("Invalid day"));
    let input_path = format!("data/{}", day);
    let file = OpenOptions::new()
        .read(true)
        .open(input_path)
        .unwrap_or_else(|_| panic!("Unknown day"));
    let mut reader = BufReader::new(file);

    let part: Part = match args[2]
        .parse::<i32>()
        .unwrap_or_else(|_| panic!("Invalid part"))
    {
        1 => Part::One,
        2 => Part::Two,
        _ => panic!("Unknown part"),
    };

    let mut problem: Box<dyn Problem> = match day {
        01 => Box::new(Day01::default()),
        02 => Box::new(Day02::default()),
        03 => Box::new(Day03::default()),
        04 => Box::new(Day04::default()),
        05 => Box::new(Day05::default()),
        06 => Box::new(Day06::default()),
        07 => Box::new(Day07::default()),
        08 => Box::new(Day08::default()),
        09 => Box::new(Day09::default()),
        10 => Box::new(Day10::default()),
        11 => Box::new(Day11::default()),
        12 => Box::new(Day12::default()),
        13 => Box::new(Day13::default()),
        14 => Box::new(Day14::default()),
        __ => panic!("Unknown day"),
    };

    problem.read_input(&mut reader);
    println!("{}", problem.solve(part));
}
