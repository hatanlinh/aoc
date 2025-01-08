use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use crate::problems::Problem;

#[derive(Default)]
pub struct Day05 {
    rules: HashMap<i32, HashSet<i32>>,
    updates: Vec<Vec<i32>>,
}

impl Day05 {
    fn check_rules(&self, update: Vec<i32>) -> (bool, usize, usize) {
        let mut is_correct_update = true;
        let mut ret_i = 0;
        let mut ret_j = 0;
        let mut appeared: HashMap<i32, usize> = HashMap::new();

        'this_update: for i in 1..update.len() {
            appeared.insert(update[i - 1], i - 1);

            if !self.rules.contains_key(&update[i]) {
                continue;
            }

            for should_not_appear in self.rules.get(&update[i]).unwrap() {
                if appeared.contains_key(&should_not_appear) {
                    is_correct_update = false;
                    ret_i = i;
                    ret_j = *appeared.get(&should_not_appear).unwrap();
                    break 'this_update;
                }
            }
        }
        (is_correct_update, ret_i, ret_j)
    }
}

impl Problem for Day05 {
    fn read_input(&mut self, reader: &mut BufReader<File>) -> bool {
        let mut in_first_part = true;
        for line in reader.lines() {
            let line = line.unwrap();
            if line.is_empty() {
                in_first_part = false;
                continue;
            }

            if in_first_part {
                let mut parts = line.split('|');
                if let (Some(sa), Some(sb)) = (parts.next(), parts.next()) {
                    let a: i32 = sa.parse().unwrap();
                    let b: i32 = sb.parse().unwrap();
                    if !self.rules.contains_key(&a) {
                        self.rules.insert(a, HashSet::new());
                    }
                    self.rules.get_mut(&a).unwrap().insert(b);
                }
            } else {
                let mut parts = line.split(',');
                let mut update: Vec<i32> = vec![];
                while let Some(si) = parts.next() {
                    update.push(si.parse::<i32>().unwrap());
                }
                self.updates.push(update);
            }
        }
        true
    }

    fn part_one(&mut self) -> String {
        let mut sum = 0;

        for update in self.updates.clone() {
            let (is_correct, _, _) = self.check_rules(update.to_vec());
            if is_correct {
                sum += update[update.len() / 2];
            }
        }

        sum.to_string()
    }

    fn part_two(&mut self) -> String {
        let mut sum = 0;

        for mut update in self.updates.clone() {
            let (is_correct, i, j) = self.check_rules(update.to_vec());
            if !is_correct {
                update.swap(i, j);

                loop {
                    let (is_correct, i, j) = self.check_rules(update.to_vec());
                    if !is_correct {
                        update.swap(i, j);
                        continue;
                    } else {
                        break;
                    }
                }

                sum += update[update.len() / 2];
            }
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

        let mut problem = Day05::default();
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
        run_test(5, 1);
    }

    #[test]
    fn part_two() {
        run_test(5, 2);
    }
}
