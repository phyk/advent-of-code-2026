use std::error::Error;

use itertools::Itertools;
use ndarray::Array2;
use rustc_hash::FxHashMap;

advent_of_code::solution!(3);

#[derive(Clone, Copy, Debug)]
struct SquareTree {
    first: u64,
    second: u64,
}

impl SquareTree {
    fn new(first: u64, second: u64) -> Self {
        SquareTree { first, second }
    }

    fn get_target_line(&self, current_line: u64) -> u64 {
        self.second - self.first + current_line
    }
}

struct PotentialSquares {
    square_base_target: FxHashMap<u64, Vec<SquareTree>>,
}

impl PotentialSquares {
    fn default() -> Self {
        PotentialSquares {
            square_base_target: FxHashMap::default(),
        }
    }

    fn insert_tree(&mut self, st: SquareTree, line: &u64) {
        let mut nothing_found = Vec::<SquareTree>::with_capacity(5);

        if let Some(content) = self.square_base_target.get_mut(line) {
            content.push(st);
        } else {
            nothing_found.push(st);
            self.square_base_target.insert(*line, nothing_found);
        }
    }
}

fn parse_input(input: &str) -> Array2<u8> {
    let lines = input.lines().collect_vec();
    let first_line = lines.first().unwrap();
    let mut output = Array2::zeros((first_line.len(), lines.len()));

    for (line_number, line) in lines.iter().enumerate() {
        for (idx, char_) in line.chars().enumerate() {
            if char_ == '#' {
                output[[idx, line_number]] = 1
            };
        }
    }
    output
}

fn check_square(
    right_corner: [usize; 2],
    bottom_left_corner: [usize; 2],
    bottom_right_corner: [usize; 2],
    forest: &Array2<u8>,
) -> bool {
    1 == forest[right_corner] && 1 == forest[bottom_left_corner] && 1 == forest[bottom_right_corner]
}

#[derive(Debug)]
enum Dimension {
    X,
    Y,
}

impl std::fmt::Display for Dimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Debug)]
struct BoundsExceeded {
    dim: Dimension,
}

impl std::fmt::Display for BoundsExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bounds exceeded for {}", self.dim)
    }
}

impl Error for BoundsExceeded {}

fn check_bounds(
    right_corner: [i32; 2],
    bottom_left_corner: [i32; 2],
    bottom_right_corner: [i32; 2],
    forest: &Array2<u8>,
) -> Result<bool, Box<dyn Error>> {
    let rightmost = TryInto::<usize>::try_into(right_corner[0])?;
    let bottommost = TryInto::<usize>::try_into(bottom_right_corner[1])?;

    if rightmost >= forest.dim().0 {
        Err(BoundsExceeded { dim: Dimension::X }.into())
    } else if bottommost >= forest.dim().1 {
        Err(BoundsExceeded { dim: Dimension::Y }.into())
    } else {
        Ok(check_square(
            [
                TryInto::<usize>::try_into(right_corner[0])?,
                TryInto::<usize>::try_into(right_corner[1])?,
            ],
            [
                TryInto::<usize>::try_into(bottom_left_corner[0])?,
                TryInto::<usize>::try_into(bottom_left_corner[1])?,
            ],
            [
                TryInto::<usize>::try_into(bottom_right_corner[0])?,
                TryInto::<usize>::try_into(bottom_right_corner[1])?,
            ],
            forest,
        ))
    }
}

fn check_squares(x: u32, y: u32, direction: (i32, i32), forest: &Array2<u8>) -> u64 {
    match check_bounds(
        [
            TryInto::<i32>::try_into(x).unwrap() + direction.0,
            TryInto::<i32>::try_into(y).unwrap() + direction.1,
        ],
        [
            TryInto::<i32>::try_into(x).unwrap() - direction.1,
            TryInto::<i32>::try_into(y).unwrap() + direction.0,
        ],
        [
            TryInto::<i32>::try_into(x).unwrap() + direction.0 - direction.1,
            TryInto::<i32>::try_into(y).unwrap() + direction.0 + direction.1,
        ],
        forest,
    ) {
        Ok(true) => 1,
        _ => 0,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let forest = parse_input(input);
    let (x_max, y_max) = forest.dim();
    let mut squares = 0_u64;

    for (x, y) in (0_u32..x_max as u32).cartesian_product(0..y_max as u32) {
        if forest[[x as usize, y as usize]] == 1 {
            for i in 1..x_max - x as usize {
                squares += check_squares(x, y, (i as i32, 0), &forest);
            }
        }
    }

    Some(squares)
}

pub fn part_one_old(input: &str) -> Option<u64> {
    let mut potential_squares = PotentialSquares::default();
    let mut found_squares = 0u64;
    let nothing_found = Vec::<SquareTree>::default();
    for (line_number, line) in input.split_terminator("\n").enumerate() {
        let line_trees = line
            .trim()
            .chars()
            .enumerate()
            .filter(|(_, char)| *char == '#')
            .map(|(pos, _)| pos as u64)
            .collect_vec();
        found_squares += potential_squares
            .square_base_target
            .get(&(line_number as u64))
            .unwrap_or(&nothing_found)
            .iter()
            .filter(|x| line_trees.contains(&x.first))
            .filter(|x| line_trees.contains(&x.second))
            .count() as u64;
        let _ = line_trees
            .iter()
            .combinations(2)
            .map(|vec_| {
                let square = SquareTree::new(**vec_.first().unwrap(), **vec_.last().unwrap());
                potential_squares.insert_tree(square, &square.get_target_line(line_number as u64));
            })
            .collect_vec();
    }
    Some(found_squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let forest = parse_input(input);
    let (x_max, y_max) = forest.dim();
    let mut squares = 0_u64;

    for (x, y) in (0_u32..x_max as u32).cartesian_product(0..y_max as u32) {
        if forest[[x as usize, y as usize]] == 1 {
            for x_dir in 1..x_max - x as usize {
                for y_dir in 0..y_max - y as usize {
                    squares += check_squares(x, y, (x_dir as i32, y_dir as i32), &forest)
                }
            }
        }
    }

    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
