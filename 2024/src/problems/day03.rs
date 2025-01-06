use regex::Regex;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day03 {
    lines: Vec<String>,
}

impl Problem for Day03 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            self.lines.push(line.unwrap());
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut sum: u64 = 0;

        let regex = Regex::new(r"mul\((\d{1}|\d{2}|\d{3}),(\d{1}|\d{2}|\d{3})\)").unwrap();
        for line in &self.lines {
            for m in regex.captures_iter(line) {
                let a: u64 = m.get(1).unwrap().as_str().parse().unwrap();
                let b: u64 = m.get(2).unwrap().as_str().parse().unwrap();
                sum += a * b;
            }
        }

        sum.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut sum: u64 = 0;
        let mut enabled: bool = true;

        let regex =
            Regex::new(r"mul\((\d{1}|\d{2}|\d{3}),(\d{1}|\d{2}|\d{3})\)|do\(\)|don't\(\)").unwrap();
        for line in &self.lines {
            for m in regex.captures_iter(line) {
                let instruction = m.get(0).unwrap().as_str();

                if instruction == "do()" {
                    enabled = true;
                } else if instruction == "don't()" {
                    enabled = false;
                } else if enabled {
                    let a: u64 = m.get(1).unwrap().as_str().parse().unwrap();
                    let b: u64 = m.get(2).unwrap().as_str().parse().unwrap();
                    sum += a * b;
                }
            }
        }

        sum.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;
    use std::fs::OpenOptions;

    use crate::problems::*;

    fn run_test(day: i32, part: i32) {
        let input_path = format!("test/{}/{}.input", day, part);
        let input_file = OpenOptions::new().read(true).open(input_path).unwrap();
        let mut reader = BufReader::new(input_file);

        let answer_path = format!("test/{}/{}.expected", day, part);
        let expected = fs::read_to_string(answer_path).unwrap();

        let mut problem = Day03::default();
        problem.read_input(&mut reader);
        assert_eq!(
            problem.solve(match part {
                1 => Part::One,
                2 => Part::Two,
                _ => panic!(),
            }),
            expected
        );
    }

    #[test]
    fn part_one() {
        run_test(3, 1);
    }

    #[test]
    fn part_two() {
        run_test(3, 2);
    }
}
