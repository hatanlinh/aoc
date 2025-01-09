use std::collections::HashSet;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Clone, Default, Eq, PartialEq, Hash)]
enum Direction {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

#[derive(Default)]
pub struct Day06 {
    start: (usize, usize),
    map: Vec<Vec<char>>,
    visited: Vec<Vec<bool>>,
    visited_directions: Vec<Vec<HashSet<Direction>>>,
    count: usize,
    direction: Direction,
}

impl Day06 {
    fn move_forward(&self) -> (i32, i32) {
        match self.direction {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }

    fn turn_right(&mut self) -> (i32, i32) {
        match self.direction {
            Direction::Up => {
                self.direction = Direction::Right;
                (0, 1)
            }
            Direction::Down => {
                self.direction = Direction::Left;
                (0, -1)
            }
            Direction::Left => {
                self.direction = Direction::Up;
                (-1, 0)
            }
            Direction::Right => {
                self.direction = Direction::Down;
                (1, 0)
            }
        }
    }

    fn is_out_of_map(&self, i: i32, j: i32) -> bool {
        i < 0 || i >= self.map.len() as i32 || j < 0 || j >= self.map[0].len() as i32
    }

    fn is_blocked(&self, i: i32, j: i32) -> bool {
        self.map[i as usize][j as usize] == '#' || self.map[i as usize][j as usize] == 'O'
    }

    fn patrol(&mut self, mut i: usize, mut j: usize) -> bool {
        let mut is_stuck = false;

        loop {
            let (x, y) = self.move_forward();
            let mut next_i = i as i32 + x;
            let mut next_j = j as i32 + y;

            if self.is_out_of_map(next_i, next_j) {
                break;
            }

            if self.is_blocked(next_i, next_j) {
                let (x, y) = self.turn_right();
                next_i = i as i32 + x;
                next_j = j as i32 + y;

                if self.is_out_of_map(next_i, next_j) {
                    break;
                }

                if self.is_blocked(next_i, next_j) {
                    let (x, y) = self.turn_right();
                    next_i = i as i32 + x;
                    next_j = j as i32 + y;

                    if self.is_out_of_map(next_i, next_j) {
                        break;
                    }
                }
            }

            i = next_i as usize;
            j = next_j as usize;
            if !self.visited[i][j] {
                self.count += 1;
                self.visited[i][j] = true;
                self.visited_directions[i][j].insert(self.direction.clone());
            } else {
                if self.visited_directions[i][j].contains(&self.direction) {
                    is_stuck = true;
                    break;
                } else {
                    self.visited_directions[i][j].insert(self.direction.clone());
                }
            }
        }

        !is_stuck
    }

    fn try_patrol(&mut self) -> bool {
        let (i, j): (usize, usize) = self.start;

        self.direction = Direction::Up;
        self.visited = vec![vec![false; self.map[0].len()]; self.map.len()];
        self.visited[i][j] = true;
        self.visited_directions = vec![vec![HashSet::new(); self.map[0].len()]; self.map.len()];
        self.visited_directions[i][j].insert(self.direction.clone());
        self.count = 1;

        self.patrol(i, j)
    }
}

impl Problem for Day06 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for (i, line) in reader.lines().enumerate() {
            let line: Vec<char> = line.unwrap().chars().collect();
            if let Some(j) = line.iter().position(|&c| c == '^') {
                self.start = (i, j);
            }
            self.map.push(line);
        }
        true
    }

    fn part_one(&mut self) -> String {
        self.try_patrol();
        self.count.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut stuck_count = 0;

        for a in 0..self.map.len() {
            for b in 0..self.map[0].len() {
                if self.map[a][b] == '.' {
                    self.map[a][b] = 'O';
                    if !self.try_patrol() {
                        stuck_count += 1;
                    }
                    self.map[a][b] = '.';
                }
            }
        }

        stuck_count.to_string()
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

        let mut problem = Day06::default();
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
        run_test(6, 1);
    }

    #[test]
    fn part_two() {
        run_test(6, 2);
    }
}
