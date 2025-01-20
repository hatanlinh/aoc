use regex::Regex;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day13 {
    lines: Vec<String>,
    ax: usize,
    ay: usize,
    bx: usize,
    by: usize,
    x: usize,
    y: usize,
    dp: Vec<Vec<usize>>,
    cache: Vec<Vec<Option<usize>>>,
}

impl Day13 {
    fn get_dp(&mut self, i: usize, j: usize) -> usize {
        if let Some(num) = self.cache[i][j] {
            return num;
        }

        let mut dp_of_a = usize::MAX;
        if i >= self.ax && j >= self.ay {
            dp_of_a = self.get_dp(i - self.ax, j - self.ay);
        }

        let mut dp_of_b = usize::MAX;
        if i >= self.bx && j >= self.by {
            dp_of_b = self.get_dp(i - self.bx, j - self.by);
        }

        let mut min = usize::MAX;
        if dp_of_a != usize::MAX && dp_of_a + 3 < min {
            min = dp_of_a + 3;
        }
        if dp_of_b != usize::MAX && dp_of_b + 1 < min {
            min = dp_of_b + 1;
        }

        self.dp[i][j] = min;
        self.cache[i][j] = Some(min);
        min
    }

    fn check_dp(&mut self) -> bool {
        self.dp[0][0] = 0;
        self.cache[0][0] = Some(0);
        self.get_dp(self.x, self.y) != usize::MAX
    }

    fn solve_by_math(&self) -> i64 {
        let d = self.ax as i64 * self.by as i64 - self.ay as i64 * self.bx as i64;
        let di = self.x as i64 * self.by as i64 - self.y as i64 * self.bx as i64;
        let dj = self.y as i64 * self.ax as i64 - self.x as i64 * self.ay as i64;

        if di % d == 0 && dj % d == 0 {
            return 3 * di / d + dj / d;
        }
        0
    }
}

impl Problem for Day13 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            self.lines.push(line.unwrap());
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut total_tokens = 0;

        let regex_a = Regex::new(r"Button A: X\+(\d+), Y\+(\d+)").unwrap();
        let regex_b = Regex::new(r"Button B: X\+(\d+), Y\+(\d+)").unwrap();
        let regex_prize = Regex::new(r"Prize: X=(\d+), Y=(\d+)").unwrap();

        for line in self.lines.clone() {
            if let Some(m) = regex_prize.captures(&line) {
                self.x = m.get(1).unwrap().as_str().parse().unwrap();
                self.y = m.get(2).unwrap().as_str().parse().unwrap();

                self.dp = vec![vec![usize::MAX; self.y + 1]; self.x + 1];
                self.cache = vec![vec![None; self.y + 1]; self.x + 1];

                if self.check_dp() {
                    total_tokens += self.dp[self.x][self.y];
                }
            } else if let Some(ma) = regex_a.captures(&line) {
                self.ax = ma.get(1).unwrap().as_str().parse().unwrap();
                self.ay = ma.get(2).unwrap().as_str().parse().unwrap();
            } else if let Some(mb) = regex_b.captures(&line) {
                self.bx = mb.get(1).unwrap().as_str().parse().unwrap();
                self.by = mb.get(2).unwrap().as_str().parse().unwrap();
            }
        }

        total_tokens.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut total_tokens = 0;

        let regex_a = Regex::new(r"Button A: X\+(\d+), Y\+(\d+)").unwrap();
        let regex_b = Regex::new(r"Button B: X\+(\d+), Y\+(\d+)").unwrap();
        let regex_prize = Regex::new(r"Prize: X=(\d+), Y=(\d+)").unwrap();

        for line in self.lines.clone() {
            if let Some(m) = regex_prize.captures(&line) {
                self.x = m.get(1).unwrap().as_str().parse().unwrap();
                self.x += 10_000_000_000_000;
                self.y = m.get(2).unwrap().as_str().parse().unwrap();
                self.y += 10_000_000_000_000;

                total_tokens += self.solve_by_math();
            } else if let Some(ma) = regex_a.captures(&line) {
                self.ax = ma.get(1).unwrap().as_str().parse().unwrap();
                self.ay = ma.get(2).unwrap().as_str().parse().unwrap();
            } else if let Some(mb) = regex_b.captures(&line) {
                self.bx = mb.get(1).unwrap().as_str().parse().unwrap();
                self.by = mb.get(2).unwrap().as_str().parse().unwrap();
            }
        }

        total_tokens.to_string()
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

        let mut problem = Day13::default();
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
        run_test(13, 1);
    }

    #[test]
    fn part_two() {
        run_test(13, 2);
    }
}
