use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use itertools::Itertools;

advent_of_code::solution!(1);

#[derive(Copy, Clone, Debug)]
struct IDCounter {
    id: u64,
    count: u64,
}

impl IDCounter {
    fn increase(&mut self) {
        self.count += 1;
    }
}

impl PartialEq for IDCounter {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for IDCounter {}

impl Hash for IDCounter {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Ord for IDCounter {
    fn cmp(&self, other: &Self) -> Ordering {
        other.count.cmp(&self.count)
    }
}

impl PartialOrd for IDCounter {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        other.count.partial_cmp(&self.count)
    }
}

fn split_input(input: &str) -> Vec<u64> {
    input
        .split("\n")
        .filter(|x| x.len() > 0)
        .map(|x| x.parse().expect("Not a number in input"))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let input_lines = split_input(input);
    let mut map = HashMap::<u64, IDCounter>::new();

    for id in input_lines.into_iter() {
        match map.get_mut(&id) {
            Some(x) => {
                x.increase();
            }
            None => {
                let entry = IDCounter { id, count: 1 };
                map.insert(id, entry);
            }
        };
    }

    let leaders: Vec<IDCounter> = map.iter().map(|(_, x)| *x).sorted().collect();
    leaders[..3].iter().map(|x| x.id).reduce(|asc, e| asc * e)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input_lines = split_input(input);
    let mut map = HashMap::<u64, IDCounter>::new();

    for id in input_lines.into_iter() {
        match map.get_mut(&id) {
            Some(x) => {
                x.increase();
            }
            None => {
                let entry = IDCounter { id, count: 1 };
                map.insert(id, entry);
            }
        };
    }

    let leaders: Vec<IDCounter> = map.iter().map(|(_, x)| *x).sorted().collect();
    leaders[leaders.len() - 3..]
        .iter()
        .map(|x| x.id)
        .reduce(|asc, e| asc * e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        println!("{result:?}");
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
