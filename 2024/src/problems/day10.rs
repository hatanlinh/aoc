use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

const ADJACENT: &[(i64, i64)] = &[(-1, 0), (0, -1), (1, 0), (0, 1)];

#[derive(Default)]
pub struct Day10 {
    map: Vec<Vec<char>>,
    visited: Vec<Vec<bool>>,
    trailheads: Vec<(usize, usize)>,
    current_score: usize,
}

impl Day10 {
    fn next_of(&self, v: char) -> char {
        match v {
            '0' => '1',
            '1' => '2',
            '2' => '3',
            '3' => '4',
            '4' => '5',
            '5' => '6',
            '6' => '7',
            '7' => '8',
            '8' => '9',
            _ => '.',
        }
    }

    fn is_next_of(&self, current: (usize, usize), next: (i64, i64)) -> bool {
        self.next_of(self.map[current.0][current.1]) == self.map[next.0 as usize][next.1 as usize]
    }

    fn boundary_check(&self, i: i64, j: i64) -> bool {
        i >= 0 && i < self.map.len() as i64 && j >= 0 && j < self.map[0].len() as i64
    }

    fn not_visited(&self, i: i64, j: i64) -> bool {
        !self.visited[i as usize][j as usize]
    }

    fn dfs(&mut self, i: usize, j: usize, count_distinct: bool) {
        self.visited[i][j] = true;

        if self.map[i][j] == '9' {
            self.current_score += 1;
            if count_distinct {
                self.visited[i][j] = false;
            }
            return;
        }

        for (x, y) in ADJACENT {
            let next_i = i as i64 + x;
            let next_j = j as i64 + y;

            if self.boundary_check(next_i, next_j)
                && self.not_visited(next_i, next_j)
                && self.is_next_of((i, j), (next_i, next_j))
            {
                self.dfs(next_i as usize, next_j as usize, count_distinct);
            }
        }

        self.visited[i][j] = false;
    }
}

impl Problem for Day10 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for (i, line) in reader.lines().enumerate() {
            let line = line.unwrap();
            self.map.push(line.chars().collect());
            for (j, c) in line.chars().enumerate() {
                if c == '0' {
                    self.trailheads.push((i, j));
                }
            }
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut score = 0;

        for (u, v) in self.trailheads.clone() {
            self.visited = vec![vec![false; self.map[0].len()]; self.map.len()];
            self.current_score = 0;
            self.dfs(u, v, false);
            score += self.current_score;
        }

        score.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut score = 0;

        for (u, v) in self.trailheads.clone() {
            self.visited = vec![vec![false; self.map[0].len()]; self.map.len()];
            self.current_score = 0;
            self.dfs(u, v, true);
            score += self.current_score;
        }

        score.to_string()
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

        let mut problem = Day10::default();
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
        run_test(10, 1);
    }

    #[test]
    fn part_two() {
        run_test(10, 2);
    }
}
