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
        1 => Box::new(Day01::default()),
        2 => Box::new(Day02::default()),
        3 => Box::new(Day03::default()),
        4 => Box::new(Day04::default()),
        5 => Box::new(Day05::default()),
        6 => Box::new(Day06::default()),
        7 => Box::new(Day07::default()),
        8 => Box::new(Day08::default()),
        9 => Box::new(Day09::default()),
        _ => panic!("Unknown day"),
    };

    problem.read_input(&mut reader);
    println!("{}", problem.solve(part));
}
