use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day11 {
    nums: Vec<i64>,
    cache: HashMap<(i64, u64), u64>,
}

impl Day11 {
    fn dfs(&mut self, num: i64, depth: u64, max_depth: u64) -> u64 {
        if depth == max_depth {
            return 1;
        }

        if self.cache.contains_key(&(num, depth)) {
            return *self.cache.get(&(num, depth)).unwrap();
        }

        if num == 0 {
            let rslt = self.dfs(1, depth + 1, max_depth);
            self.cache.insert((num, depth), rslt);
            return rslt;
        }

        let mut num_str = num.to_string();

        if num_str.len() % 2 != 0 {
            let rslt = self.dfs(num * 2024, depth + 1, max_depth);
            self.cache.insert((num, depth), rslt);
            return rslt;
        }

        let new_num = num_str.split_off(num_str.len() / 2);

        let left = num_str.parse::<i64>().unwrap();
        let right = new_num.parse::<i64>().unwrap();
        let rslt = self.dfs(left, depth + 1, max_depth) + self.dfs(right, depth + 1, max_depth);
        self.cache.insert((num, depth), rslt);
        return rslt;
    }
}

impl Problem for Day11 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            let mut parts = line.split_whitespace();
            while let Some(num) = parts.next() {
                self.nums.push(num.parse::<i64>().unwrap());
            }
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut sum: u64 = 0;

        for num in &self.nums.clone() {
            sum += self.dfs(*num, 0, 25);
        }

        sum.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut sum: u64 = 0;

        for num in &self.nums.clone() {
            sum += self.dfs(*num, 0, 75);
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

        let mut problem = Day11::default();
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
        run_test(11, 1);
    }

    #[test]
    fn part_two() {
        run_test(11, 2);
    }
}
