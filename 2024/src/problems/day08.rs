use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day08 {
    n: i64,
    m: i64,
    antennas: HashMap<char, HashSet<(i64, i64)>>,
    antinodes: HashSet<(i64, i64)>,
}

impl Day08 {
    fn try_add_antinode(&mut self, antinode: (i64, i64)) -> bool {
        let (x, y) = antinode;
        if x >= 0 && x < self.n && y >= 0 && y < self.m {
            self.antinodes.insert((x, y));
            return true;
        }
        false
    }

    fn check_antinode(&mut self, a: (i64, i64), b: (i64, i64), resonant: bool) {
        let dx = a.0 - b.0;
        let dy = a.1 - b.1;

        let (mut ax, mut ay) = a;
        if resonant {
            self.try_add_antinode((ax, ay));
        }
        loop {
            ax += dx;
            ay += dy;
            if !self.try_add_antinode((ax, ay)) || !resonant {
                break;
            }
        }

        let (mut bx, mut by) = b;
        if resonant {
            self.try_add_antinode((bx, by));
        }
        loop {
            bx -= dx;
            by -= dy;
            if !self.try_add_antinode((bx, by)) || !resonant {
                break;
            }
        }
    }

    fn check_antenna(&mut self, antenna: HashSet<(i64, i64)>, resonant: bool) {
        for (i, &a) in antenna.iter().enumerate() {
            for &b in antenna.iter().skip(i + 1) {
                self.check_antinode(a, b, resonant);
            }
        }
    }
}

impl Problem for Day08 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();

            for (i, c) in line.chars().enumerate().filter(|&(_, c)| c != '.') {
                if let None = self.antennas.get(&c) {
                    self.antennas.insert(c, HashSet::new());
                }
                self.antennas
                    .get_mut(&c)
                    .unwrap()
                    .insert((self.n, i as i64));
            }

            self.n += 1;
            self.m = line.len() as i64;
        }
        true
    }

    fn part_one(&mut self) -> String {
        for (_, antenna) in self.antennas.clone() {
            self.check_antenna(antenna, false);
        }
        self.antinodes.len().to_string()
    }

    fn part_two(&mut self) -> String {
        for (_, antenna) in self.antennas.clone() {
            self.check_antenna(antenna, true);
        }
        self.antinodes.len().to_string()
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

        let mut problem = Day08::default();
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
        run_test(8, 1);
    }

    #[test]
    fn part_two() {
        run_test(8, 2);
    }
}
