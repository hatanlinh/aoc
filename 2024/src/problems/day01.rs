use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day01 {
    left_list: Vec<i32>,
    right_list: Vec<i32>,
}

impl Problem for Day01 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            let mut parts = line.split_whitespace();
            if let (Some(lnum), Some(rnum)) = (parts.next(), parts.next()) {
                self.left_list.push(lnum.parse::<i32>().unwrap());
                self.right_list.push(rnum.parse::<i32>().unwrap());
            }
        }
        true
    }

    fn part_one(&mut self) -> String {
        self.left_list.sort();
        self.right_list.sort();

        let mut sum: i64 = 0;
        for i in 0..self.left_list.len() {
            sum += (self.left_list[i] as i64 - self.right_list[i] as i64).abs();
        }

        sum.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut occurs: HashMap<i32, i32> = HashMap::new();

        for num in &self.right_list {
            if occurs.contains_key(&num) {
                *occurs.get_mut(&num).unwrap() += 1;
            } else {
                occurs.insert(*num, 1);
            }
        }

        let mut sum: i64 = 0;
        for num in &self.left_list {
            if occurs.contains_key(&num) {
                sum += *num as i64 * occurs[&*num] as i64;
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
        let input_path = format!("test/{}/input", day);
        let input_file = OpenOptions::new().read(true).open(input_path).unwrap();
        let mut reader = BufReader::new(input_file);

        let answer_path = format!("test/{}/{}.expected", day, part);
        let expected = fs::read_to_string(answer_path).unwrap();

        let mut problem = Day01::default();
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
        run_test(1, 1);
    }

    #[test]
    fn part_two() {
        run_test(1, 2);
    }
}
