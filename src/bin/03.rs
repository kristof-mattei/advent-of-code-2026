use advent_of_code::grids::GridIter as _;
use advent_of_code::grids::grid::Grid;
use advent_of_code::{PartSolution, Parts};

advent_of_code::solution!(352);

#[derive(Debug)]
enum Cell {
    Corner,
    Empty,
}

fn parse_input(input: &str) -> Grid<Cell> {
    let raw: Vec<Vec<_>> = input
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Cell::Corner,
                    '.' => Cell::Empty,
                    _ => panic!("Invalid input"),
                })
                .collect()
        })
        .collect();

    Grid::new(raw).unwrap()
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let grid = parse_input(input);

        let mut squares: u32 = 0;

        for ((row_index, column_index), cell) in grid.row_column_index_value_iter() {
            if column_index + 1 != grid.get_row_count() && matches!(cell, Cell::Corner) {
                let row = &grid[row_index];

                for (distance, new_column_index) in (column_index + 1..grid.get_column_count())
                    .zip(1_usize..)
                    .map(|(a, b)| (b, a))
                {
                    // to the right we have a Corner
                    if matches!(&row[new_column_index], Cell::Corner)
                        // and going down we remain in the grid
                        && distance + row_index < grid.get_row_count()
                        && matches!(&grid[row_index + distance][column_index], Cell::Corner)
                        && matches!(&grid[row_index + distance][new_column_index], Cell::Corner)
                    {
                        squares += 1;
                    }
                }
            }
        }

        squares.into()
    }

    fn part_2(&self, _input: &str) -> PartSolution {
        None.into()
    }
}

#[cfg(test)]
mod test {
    mod part_1 {
        use advent_of_code::{PartSolution, test_example_part_1, test_part_1};

        #[test]
        fn outcome() {
            test_part_1!(352);
        }

        #[test]
        fn example() {
            test_example_part_1!(PartSolution::U32(1), 1);
            test_example_part_1!(PartSolution::U32(1), 2);
            test_example_part_1!(PartSolution::U32(1), 3);
            test_example_part_1!(PartSolution::U32(1), 4);
            test_example_part_1!(PartSolution::U32(2), 5);
            test_example_part_1!(PartSolution::U32(2), 6);
            test_example_part_1!(PartSolution::U32(2), 7);
            test_example_part_1!(PartSolution::U32(2), 8);
            test_example_part_1!(PartSolution::U32(5), 9);
            test_example_part_1!(PartSolution::U32(30), 10);
        }
    }

    mod part_2 {
        use advent_of_code::{PartSolution, test_example_part_2, test_part_2};

        #[test]
        fn outcome() {
            test_part_2!(PartSolution::None);
        }

        #[test]
        fn example() {
            test_example_part_2!(PartSolution::None, 1);
        }
    }
}
