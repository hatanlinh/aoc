use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day09 {
    files: Vec<usize>,
    not_moved: Vec<usize>,
    free_space: Vec<usize>,
    defrags: Vec<Vec<(usize, usize)>>,
}

impl Problem for Day09 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        for line in reader.lines() {
            let line = line.unwrap();
            for (i, c) in line.chars().enumerate() {
                if i % 2 == 0 {
                    self.files.push(c.to_digit(10).unwrap() as usize);
                    self.not_moved.push(1);
                } else {
                    self.free_space.push(c.to_digit(10).unwrap() as usize);
                    self.defrags.push(Vec::new());
                }
            }
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut checksum = 0;

        let mut m: usize = 0;
        let mut i: usize = 0;
        loop {
            if i < self.files.len() {
                for _ in 0..self.files[i] {
                    checksum += i * m;
                    m += 1;
                }
            }

            let mut j = self.free_space[i];
            while j > 0 && i < self.files.len() - 1 {
                let last_pos = self.files.len() - 1;
                if self.files[last_pos] > 0 {
                    checksum += last_pos * m;
                    self.files[last_pos] -= 1;
                    m += 1;
                    j -= 1;
                }
                if self.files[last_pos] == 0 {
                    self.files.remove(last_pos);
                }
            }

            i += 1;
            if i >= self.files.len() {
                break;
            }
        }

        checksum.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut checksum = 0;

        for i in (0..self.files.len()).rev() {
            for j in 0..i {
                if self.free_space[j] >= self.files[i] {
                    self.defrags[j].push((i, self.files[i]));
                    self.free_space[j] -= self.files[i];
                    self.not_moved[i] = 0;
                    break;
                }
            }
        }

        let mut m = 0;
        let mut i = 0;
        let mut j = 0;
        loop {
            for _ in 0..self.files[i] {
                checksum += i * self.not_moved[i] * m;
                m += 1;
            }

            if j < self.defrags.len() {
                for (id, count) in self.defrags[j].iter() {
                    for _ in 0..*count {
                        checksum += id * m;
                        m += 1;
                    }
                }
            }

            if j < self.free_space.len() {
                for _ in 0..self.free_space[j] {
                    m += 1;
                }
            }

            i += 1;
            j += 1;
            if i >= self.files.len() {
                break;
            }
        }

        checksum.to_string()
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

        let mut problem = Day09::default();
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
        run_test(9, 1);
    }

    #[test]
    fn part_two() {
        run_test(9, 2);
    }
}
