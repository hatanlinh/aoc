use std::fs::File;
use std::io::BufReader;

pub enum Part {
    One,
    Two,
}

pub trait Problem {
    fn part_one(&mut self) -> String;
    fn part_two(&mut self) -> String;
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool;
    fn solve(&mut self, part: Part) -> String {
        match part {
            Part::One => return self.part_one(),
            Part::Two => return self.part_two(),
        }
    }
}

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;
pub mod day13;
pub mod day14;

pub use day01::*;
pub use day02::*;
pub use day03::*;
pub use day04::*;
pub use day05::*;
pub use day06::*;
pub use day07::*;
pub use day08::*;
pub use day09::*;
pub use day10::*;
pub use day11::*;
pub use day12::*;
pub use day13::*;
pub use day14::*;
