use std::collections::VecDeque;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Clone)]
enum Direction {
    Top,
    Down,
    Left,
    Right,
}

const ADJACENT: &[(i32, i32, Direction)] = &[
    (-1, 0, Direction::Top),
    (0, -1, Direction::Left),
    (1, 0, Direction::Down),
    (0, 1, Direction::Right),
];

#[derive(Clone)]
struct Covered {
    top: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Covered {
    fn set(&mut self, dir: Direction, val: bool) {
        match dir {
            Direction::Top => self.top = val,
            Direction::Down => self.down = val,
            Direction::Left => self.left = val,
            Direction::Right => self.right = val,
        }
    }

    fn merge(&mut self, covered: &Covered) {
        if covered.top {
            self.top = false;
        }
        if covered.down {
            self.down = false;
        }
        if covered.left {
            self.left = false;
        }
        if covered.right {
            self.right = false;
        }
    }

    fn count(&self) -> u64 {
        let mut rslt = 0;

        if self.top {
            rslt += 1;
        }
        if self.down {
            rslt += 1;
        }
        if self.left {
            rslt += 1;
        }
        if self.right {
            rslt += 1;
        }

        rslt
    }
}

#[derive(Default)]
pub struct Day12 {
    n: usize,
    m: usize,
    map: Vec<Vec<char>>,
    is_checked: Vec<Vec<bool>>,
    covered: Vec<Vec<Option<Covered>>>,
}

impl Day12 {
    fn get_adjacent_plots(&self, i: usize, j: usize) -> Vec<(usize, usize, Direction)> {
        let mut rslt: Vec<(usize, usize, Direction)> = Vec::new();

        for (x, y, dir) in ADJACENT {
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

            rslt.push((next_i as usize, next_j as usize, dir.clone()));
        }

        rslt
    }

    fn count_covered(&self, i: usize, j: usize) -> Covered {
        let mut covered = Covered {
            top: true,
            down: true,
            left: true,
            right: true,
        };

        for (_, _, dir) in self.get_adjacent_plots(i, j) {
            covered.set(dir, false);
        }

        covered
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

            for (next_i, next_j, _) in self.get_adjacent_plots(i, j) {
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

    fn check_area_price_side(&mut self, a: usize, b: usize) -> u64 {
        let mut area: u64 = 0;
        let mut side: u64 = 0;
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

        let covered = self.count_covered(a, b);
        self.covered[a][b] = Some(covered);
        queue.push_back((a, b));

        while !queue.is_empty() {
            area += 1;

            let (i, j) = queue.pop_front().unwrap();
            let mut new_side = self.covered[i][j].as_ref().unwrap().clone();

            for (next_i, next_j, _) in self.get_adjacent_plots(i, j) {
                if let Some(ac) = &self.covered[next_i][next_j] {
                    if self.is_checked[next_i][next_j] {
                        new_side.merge(&ac);
                    }
                } else {
                    let covered = self.count_covered(next_i, next_j);
                    self.covered[next_i][next_j] = Some(covered);
                    queue.push_back((next_i, next_j));
                }
            }

            self.is_checked[i][j] = true;
            side += new_side.count();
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

        self.covered = vec![vec![None; self.m]; self.n];
        self.is_checked = vec![vec![false; self.m]; self.n];
        for i in 0..self.n {
            for j in 0..self.m {
                if let None = self.covered[i][j] {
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
