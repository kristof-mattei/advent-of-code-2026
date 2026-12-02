use advent_of_code_2026::shared::{PartSolution, Parts};

advent_of_code_2026::solution!();

const COLOR_COUNT: usize = 6;

#[derive(Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    #[expect(
        clippy::as_conversions,
        reason = "fieldless enum to its discriminant is lossless"
    )]
    fn index(self) -> usize {
        self as usize
    }
}

fn parse_input(input: &str) -> Vec<Color> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid color: {}", c),
        })
        .collect()
}

fn distance(from: Color, to: Color) -> usize {
    ((to.index() + COLOR_COUNT - 1 - from.index()) % COLOR_COUNT) + 1
}

fn travel(instructions: &[Color]) -> usize {
    let mut position = Color::Red;

    let mut distance_traveled = 0;

    for next_color in instructions {
        distance_traveled += distance(position, *next_color);

        position = *next_color;
    }

    distance_traveled
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let instructions = parse_input(input);

        travel(&instructions).into()
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let mut counts = [0_usize; COLOR_COUNT];

        for color in parse_input(input) {
            counts[color.index()] += 1;
        }

        let mut position = Color::Red;

        let mut distance_traveled = 0;

        for color in [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ] {
            let count = counts[color.index()];

            // prevents adding a move to an absent color, because `distance` never returns 0
            if count > 0 {
                distance_traveled += distance(position, color) + (count - 1) * COLOR_COUNT;

                position = color;
            }
        }

        distance_traveled.into()
    }
}

#[cfg(test)]
mod test {
    mod part_1 {
        use advent_of_code_2026::{test_example_part_1, test_part_1};

        use crate::{Color, distance};

        #[test]
        fn distances() {
            let colors = [
                Color::Red,
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::Blue,
                Color::Violet,
            ];

            for (from_index, from) in colors.into_iter().enumerate() {
                let mut rotated = colors;
                rotated.rotate_left(from_index + 1);

                for (index, to) in rotated.into_iter().enumerate() {
                    assert_eq!(distance(from, to), index + 1,);
                }
            }
        }

        #[test]
        fn outcome() {
            test_part_1!(3270);
        }

        #[test]
        fn example() {
            test_example_part_1!(16, 1);
        }
    }

    mod part_2 {
        use advent_of_code_2026::{test_example_part_2, test_part_2};

        #[test]
        fn outcome() {
            test_part_2!(5431);
        }

        #[test]
        fn example() {
            test_example_part_2!(32, 2);
        }
    }
}
