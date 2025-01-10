use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

const OPERATORS_ONE: &[&str] = &["+", "*"];
const OPERATORS_TWO: &[&str] = &["+", "*", "||"];

#[derive(Default)]
pub struct Day07<'a> {
    test_values: Vec<u64>,
    number_values: Vec<Vec<u64>>,
    operator: Vec<&'a str>,
    could_be_true: bool,
    sum_calibration: u64,
}

impl<'a> Day07<'a> {
    fn calculate_test(&mut self, i: usize) -> u64 {
        let mut test = self.number_values[i][0];

        for j in 1..self.number_values[i].len() {
            match self.operator[j] {
                "+" => {
                    test += self.number_values[i][j];
                }
                "*" => {
                    test *= self.number_values[i][j];
                }
                "||" => {
                    let new_test = test.to_string() + &self.number_values[i][j].to_string();
                    test = new_test.parse::<u64>().unwrap();
                }
                _ => (),
            }
        }

        test
    }

    fn back_trace(&mut self, operators: &'a [&'a str], i: usize, j: usize) {
        for op in operators {
            self.operator[j] = *op;

            if j == self.number_values[i].len() - 1 {
                if self.calculate_test(i) == self.test_values[i] {
                    self.could_be_true = true;
                }
            } else {
                self.back_trace(operators, i, j + 1);
            }
        }
    }

    fn try_calibrate(&mut self, operators: &'a [&'a str]) -> u64 {
        self.sum_calibration = 0;

        for i in 0..self.test_values.len() {
            self.operator.resize(self.number_values[i].len(), "");
            self.could_be_true = false;

            self.back_trace(operators, i, 1);

            if self.could_be_true {
                self.sum_calibration += self.test_values[i];
            }
        }

        self.sum_calibration
    }
}

impl<'a> Problem for Day07<'_> {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            if let Some((tv, ns)) = line.split_once(':') {
                self.test_values.push(tv.parse::<u64>().unwrap());

                let mut nums: Vec<u64> = Vec::new();
                let mut iter = ns.split_whitespace();
                while let Some(n) = iter.next() {
                    nums.push(n.parse::<u64>().unwrap());
                }

                self.number_values.push(nums);
            };
        }
        true
    }

    fn part_one(&mut self) -> String {
        self.try_calibrate(OPERATORS_ONE).to_string()
    }

    fn part_two(&mut self) -> String {
        self.try_calibrate(OPERATORS_TWO).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;
    use std::fs::OpenOptions;

    use crate::problems::*;

    fn run_test(day: i32, part: i32) {
        let input_path = format!("test/{}/input", day);
        let input_file = OpenOptions::new().read(true).open(input_path).unwrap();
        let mut reader = BufReader::new(input_file);

        let answer_path = format!("test/{}/{}.expected", day, part);
        let expected = fs::read_to_string(answer_path).unwrap();

        let mut problem = Day07::default();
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
        run_test(7, 1);
    }

    #[test]
    fn part_two() {
        run_test(7, 2);
    }
}
