use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(PartialEq)]
enum Order {
    Ascend,
    Descend,
    Unknown,
}

#[derive(Default)]
pub struct Day02 {
    reports: Vec<Vec<i32>>,
}

impl Day02 {
    fn check_safety(&self, report: &Vec<i32>) -> bool {
        let mut is_safe = true;
        let mut order = Order::Unknown;

        for i in 1..report.len() {
            if report[i] == report[i - 1] {
                is_safe = false;
                break;
            }

            if order == Order::Unknown {
                order = match report[i] > report[i - 1] {
                    true => Order::Ascend,
                    false => Order::Descend,
                }
            }

            match order {
                Order::Ascend => {
                    let distant = report[i] - report[i - 1];
                    if distant < 1 || distant > 3 {
                        is_safe = false;
                        break;
                    }
                }
                Order::Descend => {
                    let distant = report[i - 1] - report[i];
                    if distant < 1 || distant > 3 {
                        is_safe = false;
                        break;
                    }
                }
                _ => panic!(),
            }
        }

        is_safe
    }
}

impl Problem for Day02 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            let mut parts = line.split_whitespace();
            let mut report: Vec<i32> = vec![];
            while let Some(num) = parts.next() {
                report.push(num.parse::<i32>().unwrap());
            }
            self.reports.push(report);
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut safe_report = 0;

        for report in &self.reports {
            if self.check_safety(&report) {
                safe_report += 1;
            }
        }

        safe_report.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut safe_report = 0;

        'outer: for report in &self.reports {
            if self.check_safety(&report) {
                safe_report += 1;
                continue;
            }

            for to_remove in 0..report.len() {
                let dampened_report: Vec<i32> = report
                    .into_iter()
                    .enumerate()
                    .filter(|(i, _)| *i != to_remove)
                    .map(|(_, value)| *value)
                    .collect();

                if self.check_safety(&dampened_report) {
                    safe_report += 1;
                    continue 'outer;
                }
            }
        }

        safe_report.to_string()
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

        let mut problem = Day02::default();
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
        run_test(2, 1);
    }

    #[test]
    fn part_two() {
        run_test(2, 2);
    }
}
