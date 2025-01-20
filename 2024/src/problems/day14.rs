use regex::Regex;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

const DURATION: i64 = 100;

#[cfg(test)]
const WIDTH: i64 = 11;
#[cfg(not(test))]
const WIDTH: i64 = 101;

#[cfg(test)]
const HEIGHT: i64 = 7;
#[cfg(not(test))]
const HEIGHT: i64 = 103;

#[derive(Default)]
struct Quadrant {
    top_left: i64,
    top_right: i64,
    bottom_left: i64,
    bottom_right: i64,
}

impl Quadrant {
    fn get_score(&self) -> i64 {
        self.top_left * self.top_right * self.bottom_left * self.bottom_right
    }

    fn predict_location(&mut self, px: i64, py: i64, vx: i64, vy: i64) {
        let lx = ((px + vx * DURATION) % WIDTH + WIDTH) % WIDTH;
        let ly = ((py + vy * DURATION) % HEIGHT + HEIGHT) % HEIGHT;

        if lx < WIDTH / 2 && ly < HEIGHT / 2 {
            self.top_left += 1;
        } else if lx < WIDTH / 2 && ly > HEIGHT / 2 {
            self.bottom_left += 1;
        } else if lx > WIDTH / 2 && ly < HEIGHT / 2 {
            self.top_right += 1;
        } else if lx > WIDTH / 2 && ly > HEIGHT / 2 {
            self.bottom_right += 1;
        }
    }
}

#[derive(Default)]
pub struct Day14 {
    lines: Vec<String>,
    quadrant: Quadrant,
}

impl Problem for Day14 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            self.lines.push(line.unwrap());
        }
        true
    }

    fn part_one(&mut self) -> String {
        let regex = Regex::new(r"p=(\d+),(\d+) v=(-?\d+),(-?\d+)").unwrap();

        for line in &self.lines {
            if let Some(m) = regex.captures(&line) {
                let px = m.get(1).unwrap().as_str().parse().unwrap();
                let py = m.get(2).unwrap().as_str().parse().unwrap();
                let vx = m.get(3).unwrap().as_str().parse().unwrap();
                let vy = m.get(4).unwrap().as_str().parse().unwrap();

                self.quadrant.predict_location(px, py, vx, vy);
            }
        }

        self.quadrant.get_score().to_string()
    }

    fn part_two(&mut self) -> String {
        String::new()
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

        let mut problem = Day14::default();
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
        run_test(14, 1);
    }

    #[test]
    fn part_two() {
        run_test(14, 2);
    }
}
