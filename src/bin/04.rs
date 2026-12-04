use std::error::Error;
use std::fmt::Display;

use itertools::Itertools;

advent_of_code::solution!(4);

struct RequiredLetter {
    letter: char,
    position: usize,
}

struct Pattern {
    pattern: Vec<char>,
}
impl Pattern {
    fn default() -> Self {
        Pattern { pattern: vec![] }
    }
    fn update(&mut self, letter: &RequiredLetter) {
        while self.pattern.len() < letter.position {
            self.pattern.push('?')
        }
        if self.pattern.len() == letter.position {
            self.pattern.push(letter.letter);
        } else {
            self.pattern.push(letter.letter);
            self.pattern.swap_remove(letter.position);
        }
    }
}
impl Display for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let res_str: String = self.pattern.clone().into_iter().collect();
        write!(f, "{res_str}")
    }
}

#[derive(Debug)]
struct ImpossiblePattern {}

impl Display for ImpossiblePattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pattern not possible")
    }
}
impl Error for ImpossiblePattern {}

impl RequiredLetter {
    fn new(position: usize, letter: char) -> Self {
        RequiredLetter { position, letter }
    }

    fn check_requirement(
        &self,
        sequence: &mut Pattern,
        sequence_len: usize,
    ) -> Result<(), Box<dyn Error>> {
        let required_position = self.position % sequence_len;
        let digit = sequence.pattern.get(required_position);
        match digit {
            Some('?') => {
                sequence.update(&RequiredLetter::new(required_position, self.letter));
                Ok(())
            }
            None => {
                sequence.update(&RequiredLetter::new(required_position, self.letter));
                Ok(())
            }
            Some(char) => {
                if char == &self.letter {
                    Ok(())
                } else {
                    Err(ImpossiblePattern {}.into())
                }
            }
        }
    }
}

fn get_lower_bound(requirements: &[RequiredLetter]) -> usize {
    requirements
        .iter()
        .map(|req| req.letter)
        .unique()
        .collect_vec()
        .len()
}
fn check_requirements(
    requirements: &Vec<RequiredLetter>,
    pattern_length: usize,
) -> Result<(), Box<dyn Error>> {
    let mut pattern = Pattern::default();
    for requirement in requirements {
        requirement.check_requirement(&mut pattern, pattern_length)?
    }
    Ok(())
}

fn calc_single_barcode(input: &str) -> usize {
    let requirements = input
        .trim()
        .chars()
        .enumerate()
        .filter(|(_, k)| *k != '?')
        .map(|(idx, char_)| RequiredLetter::new(idx, char_))
        .collect_vec();

    let lower_bound = get_lower_bound(&requirements);

    if lower_bound == 0 {
        1
    } else {
        let mut matched = 0;
        for try_len in lower_bound.. {
            match check_requirements(&requirements, try_len) {
                Ok(_) => {
                    matched = try_len;
                    break;
                }
                _ => continue,
            }
        }

        matched
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut sum_lens = 0;
    for line in input.lines() {
        sum_lens += calc_single_barcode(line);
    }

    Some(sum_lens as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let trimmed_newline = input.replace("\n", "");
    Some(calc_single_barcode(&trimmed_newline) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
