use std::collections::HashSet;

use itertools::Itertools;

use crate::Operations::{Append, Divide, Multiply, Oktal, Replace};

advent_of_code::solution!(5);

enum Operations {
    Append,
    Multiply,
    Divide,
    Replace,
    Oktal,
}

struct Op {
    number: u64,
    second_number: Option<u64>,
    operation: Operations,
}

fn to_oktal(number: u64) -> u64 {
    let mut oktal_number = 0;
    let mut current_number = number;
    let mut iteration = 0;
    while current_number > 0 {
        oktal_number += 10_u64.pow(iteration) * (current_number % 8);
        current_number /= 8;
        iteration += 1;
    }
    oktal_number
}

fn replace_digits(number: u64, digit_to_replace: u64, digit_to_input: u64) -> u64 {
    if number == digit_to_replace {
        digit_to_input
    } else {
        let mut replaced_number = 0;
        let mut current_number = number;
        let mut iteration = 0;
        while current_number > 0 {
            if current_number % 10 == digit_to_replace {
                replaced_number += 10_u64.pow(iteration) * digit_to_input;
            } else {
                replaced_number += 10_u64.pow(iteration) * (current_number % 10);
            }
            current_number /= 10;
            iteration += 1;
        }
        replaced_number
    }
}

impl Op {
    fn new(number: u64, operation: Operations) -> Self {
        Op {
            number,
            second_number: None,
            operation,
        }
    }

    fn new_replace(number: u64, second_number: u64) -> Self {
        Op {
            number,
            second_number: Some(second_number),
            operation: Operations::Replace,
        }
    }

    fn apply(&self, number: u64) -> u64 {
        match self.operation {
            Divide => number / self.number,
            Multiply => number * self.number,
            Append => {
                if number > 0 {
                    number * 10 + self.number
                } else {
                    self.number
                }
            }
            Oktal => to_oktal(number),
            Replace => replace_digits(number, self.number, self.second_number.unwrap()),
        }
    }
}

fn parse_input(input: &str) -> Vec<Op> {
    input
        .trim()
        .split(" ")
        .map(|descriptor| match descriptor {
            "[oct]" => Op::new(8, Oktal),
            "[bksp]" => Op::new(10, Divide),
            _ => {
                let len = descriptor.len();
                if descriptor.contains("*") {
                    Op::new(descriptor[len - 2..len - 1].parse().unwrap(), Multiply)
                } else if descriptor.contains("/") {
                    Op::new(descriptor[len - 2..len - 1].parse().unwrap(), Divide)
                } else if descriptor.contains("->") {
                    Op::new_replace(
                        descriptor[1..2].parse().unwrap(),
                        descriptor[len - 2..len - 1].parse().unwrap(),
                    )
                } else {
                    Op::new(descriptor[1..len - 1].parse().unwrap(), Append)
                }
            }
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops = parse_input(input);

    let mut found_numbers = HashSet::<u64>::default();
    found_numbers.insert(0);
    let mut found_numbers_last_round = vec![0];

    for _ in 0..3 {
        let mut found_numbers_this_round = Vec::default();
        for number in found_numbers_last_round {
            for op in &ops {
                let new_number = op.apply(number);
                if found_numbers.insert(new_number) {
                    found_numbers_this_round.push(new_number);
                }
            }
        }
        found_numbers_last_round = found_numbers_this_round;
    }

    Some(found_numbers.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops = parse_input(input);

    let mut found_numbers = HashSet::<u64>::default();
    found_numbers.insert(0);
    let mut found_numbers_last_round = vec![0];

    while !found_numbers_last_round.is_empty() {
        let mut found_numbers_this_round = Vec::default();
        for number in found_numbers_last_round {
            for op in &ops {
                let new_number = op.apply(number);
                if new_number / 10000 > 0 {
                    continue;
                }
                if found_numbers.insert(new_number) {
                    found_numbers_this_round.push(new_number);
                }
            }
        }
        found_numbers_last_round = found_numbers_this_round;
    }

    Some(found_numbers.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
