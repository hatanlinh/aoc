use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

const XMAS_DIRECTION: &[(i32, i32)] = &[
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

const X_OF_MAS_ADJACENT: &[((i32, i32), (i32, i32))] = &[((-1, -1), (1, 1)), ((-1, 1), (1, -1))];

#[derive(Default)]
pub struct Day04 {
    map: Vec<Vec<char>>,
    count: usize,
}

impl Day04 {
    fn is_next_of(&self, first: char, second: char) -> bool {
        match first {
            'X' => second == 'M',
            'M' => second == 'A',
            'A' => second == 'S',
            _ => false,
        }
    }

    fn search_xmas(&mut self, x: usize, y: usize) {
        for (u, v) in XMAS_DIRECTION {
            let mut i = x;
            let mut j = y;

            loop {
                if self.map[i as usize][j as usize] == 'S' {
                    self.count += 1;
                    break;
                }

                let next_i = i as i32 + u;
                let next_j = j as i32 + v;
                if next_i < 0
                    || next_i >= self.map.len() as i32
                    || next_j < 0
                    || next_j >= self.map[0].len() as i32
                {
                    break;
                }

                if !self.is_next_of(self.map[i][j], self.map[next_i as usize][next_j as usize]) {
                    break;
                }

                i = next_i as usize;
                j = next_j as usize;
            }
        }
    }

    fn search_x_of_mas(&mut self, x: usize, y: usize) {
        let mut mas_count = 0;

        for ((u, v), (m, n)) in X_OF_MAS_ADJACENT {
            let i = x as i32 + u;
            let j = y as i32 + v;
            let k = x as i32 + m;
            let l = y as i32 + n;

            if i < 0 || i >= self.map.len() as i32 {
                continue;
            }
            if j < 0 || j >= self.map[0].len() as i32 {
                continue;
            }
            if k < 0 || k >= self.map.len() as i32 {
                continue;
            }
            if l < 0 || l >= self.map[0].len() as i32 {
                continue;
            }

            if self.map[i as usize][j as usize] == 'M' && self.map[k as usize][l as usize] == 'S' {
                mas_count += 1;
            } else if self.map[i as usize][j as usize] == 'S'
                && self.map[k as usize][l as usize] == 'M'
            {
                mas_count += 1;
            }
        }

        if mas_count == 2 {
            self.count += 1;
        }
    }
}

impl Problem for Day04 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            self.map.push(line.unwrap().chars().collect());
        }
        true
    }

    fn part_one(&mut self) -> String {
        self.count = 0;

        for x in 0..self.map.len() {
            for y in 0..self.map[0].len() {
                if self.map[x][y] == 'X' {
                    self.search_xmas(x, y);
                }
            }
        }

        self.count.to_string()
    }

    fn part_two(&mut self) -> String {
        self.count = 0;

        for x in 0..self.map.len() {
            for y in 0..self.map[0].len() {
                if self.map[x][y] == 'A' {
                    self.search_x_of_mas(x, y);
                }
            }
        }

        self.count.to_string()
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

        let mut problem = Day04::default();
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
        run_test(4, 1);
    }

    #[test]
    fn part_two() {
        run_test(4, 2);
    }
}
