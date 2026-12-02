use itertools::Itertools;
use log::debug;

advent_of_code::solution!(2);

#[derive(Debug, Clone)]
struct Color {
    token: u64,
}

struct Event {
    current_color: Color,
    dist_travelled: u64,
}

impl Color {
    fn new(token: char) -> Self {
        match token {
            'r' => Color { token: 0 },
            'o' => Color { token: 1 },
            'y' => Color { token: 2 },
            'g' => Color { token: 3 },
            'b' => Color { token: 4 },
            'v' => Color { token: 5 },
            _ => panic!("Token not allowed!"),
        }
    }

    fn ordering_value(&self) -> u64 {
        match self.token {
            0 => 6,
            _ => self.token,
        }
    }

    fn to_char(&self) -> char {
        match self.token {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => panic!("Token not allowed"),
        }
    }
}
impl Event {
    fn default() -> Self {
        Event {
            current_color: Color::new('r'),
            dist_travelled: 0,
        }
    }

    fn goto(&mut self, other: Color) -> &Self {
        self.dist_travelled += match other.token > self.current_color.token {
            true => other.token - self.current_color.token,
            false => other.token + 6 - self.current_color.token,
        };
        self.current_color = other;

        self
    }
}
pub fn part_one(input: &str) -> Option<u64> {
    let mut starting_point = Event::default();
    for instruction in input.chars() {
        if instruction == '\n' {
            break;
        }
        starting_point.goto(Color::new(instruction));
    }

    Some(starting_point.dist_travelled)
}

pub fn part_two(input: &str) -> Option<u64> {
    let sorted: Vec<Color> = input[..input.len() - 1]
        .chars()
        .into_iter()
        .map(|x| Color::new(x))
        .sorted_by(|a, b| Ord::cmp(&a.ordering_value(), &b.ordering_value()))
        .rev()
        .collect();
    debug!(
        "{:?}",
        sorted
            .clone()
            .into_iter()
            .map(|x| x.to_char())
            .collect::<String>()
    );

    let mut starting_point = Event::default();
    for instruction in sorted {
        starting_point.goto(instruction);
    }

    Some(starting_point.dist_travelled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }
}
