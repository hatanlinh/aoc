use std::collections::VecDeque;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

const ADJACENT: &[(i32, i32)] = &[(-1, 0), (0, -1), (1, 0), (0, 1)];
const L_SHAPES: &[((i32, i32), (i32, i32), (i32, i32))] = &[
    ((-1, 0), (0, 1), (-1, 1)),
    ((0, 1), (1, 0), (1, 1)),
    ((1, 0), (0, -1), (1, -1)),
    ((0, -1), (-1, 0), (-1, -1)),
];

#[derive(Default)]
pub struct Day12 {
    n: usize,
    m: usize,
    map: Vec<Vec<char>>,
    is_checked: Vec<Vec<bool>>,
}

impl Day12 {
    fn get_adjacent_plots(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        let mut rslt: Vec<(usize, usize)> = Vec::new();

        for (x, y) in ADJACENT {
            let next_i = i as i32 + x;
            let next_j = j as i32 + y;

            if next_i < 0 || next_i >= self.n as i32 {
                continue;
            }
            if next_j < 0 || next_j >= self.m as i32 {
                continue;
            }

            if self.map[i][j] != self.map[next_i as usize][next_j as usize] {
                continue;
            }

            rslt.push((next_i as usize, next_j as usize));
        }

        rslt
    }

    fn check_area_price_perimeter(&mut self, a: usize, b: usize) -> u64 {
        let mut area: u64 = 0;
        let mut perimeter: u64 = 0;
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

        self.is_checked[a][b] = true;
        queue.push_back((a, b));

        while !queue.is_empty() {
            let (i, j) = queue.pop_front().unwrap();
            let mut current_perimeter = 4;

            area += 1;

            for (next_i, next_j) in self.get_adjacent_plots(i, j) {
                current_perimeter -= 1;
                if !self.is_checked[next_i][next_j] {
                    self.is_checked[next_i][next_j] = true;
                    queue.push_back((next_i, next_j));
                }
            }

            perimeter += current_perimeter;
        }

        area * perimeter
    }

    fn check_same_area(&self, i: usize, j: usize, x: i32, y: i32) -> bool {
        let next_i = i as i32 + x;
        let next_j = j as i32 + y;

        if next_i < 0 || next_i >= self.n as i32 {
            return false;
        }

        if next_j < 0 || next_j >= self.m as i32 {
            return false;
        }

        self.map[i][j] == self.map[next_i as usize][next_j as usize]
    }

    fn count_corners(&self, i: usize, j: usize) -> u64 {
        let mut rslt = 0;

        for ((x1, y1), (x2, y2), (x3, y3)) in L_SHAPES {
            let same_area_1 = self.check_same_area(i, j, *x1, *y1);
            let same_area_2 = self.check_same_area(i, j, *x2, *y2);
            let same_area_3 = self.check_same_area(i, j, *x3, *y3);

            if !same_area_1 && !same_area_2 {
                rslt += 1;
            }

            if same_area_1 && same_area_2 && !same_area_3 {
                rslt += 1;
            }
        }

        rslt
    }

    fn check_area_price_side(&mut self, a: usize, b: usize) -> u64 {
        let mut area: u64 = 0;
        let mut side: u64 = 0;
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

        self.is_checked[a][b] = true;
        queue.push_back((a, b));

        while !queue.is_empty() {
            let (i, j) = queue.pop_front().unwrap();

            area += 1;
            side += self.count_corners(i, j);

            for (next_i, next_j) in self.get_adjacent_plots(i, j) {
                if !self.is_checked[next_i][next_j] {
                    self.is_checked[next_i][next_j] = true;
                    queue.push_back((next_i, next_j));
                }
            }
        }

        area * side
    }
}

impl Problem for Day12 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            self.map.push(line.chars().collect());
        }
        self.n = self.map.len();
        self.m = self.map[0].len();
        true
    }

    fn part_one(&mut self) -> String {
        let mut total_price: u64 = 0;

        self.is_checked = vec![vec![false; self.m]; self.n];
        for i in 0..self.n {
            for j in 0..self.m {
                if !self.is_checked[i][j] {
                    total_price += self.check_area_price_perimeter(i, j);
                }
            }
        }

        total_price.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut total_price: u64 = 0;

        self.is_checked = vec![vec![false; self.m]; self.n];
        for i in 0..self.n {
            for j in 0..self.m {
                if !self.is_checked[i][j] {
                    total_price += self.check_area_price_side(i, j);
                }
            }
        }

        total_price.to_string()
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

        let mut problem = Day12::default();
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
        run_test(12, 1);
    }

    #[test]
    fn part_two() {
        run_test(12, 2);
    }
}
