#[macro_export]
#[expect(clippy::crate_in_macro_def, reason = "We do want the parent one")]
macro_rules! test_part_1 {
    ($value:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_inputs;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        if std::env::var("CI").is_err() {
            assert_eq!($value, (Solution {}).part_1(&read_file_inputs(&DAY)));
        }
    }};
}

#[macro_export]
#[expect(clippy::crate_in_macro_def, reason = "We do want the parent one")]
macro_rules! test_part_2 {
    ($value:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_inputs;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        if std::env::var("CI").is_err() {
            assert_eq!($value, (Solution {}).part_2(&read_file_inputs(&DAY)));
        }
    }};
}

#[macro_export]
#[expect(clippy::crate_in_macro_def, reason = "We do want the parent one")]
macro_rules! test_example_part_1 {
    ($value:literal, $part:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_examples_part;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        assert_eq!(
            $value,
            (Solution {}).part_1(&read_file_examples_part(&DAY, $part))
        );
    }};
    ($value:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_examples;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        assert_eq!($value, (Solution {}).part_1(&read_file_examples(&DAY)));
    }};
}

#[macro_export]
#[expect(clippy::crate_in_macro_def, reason = "We do want the parent one")]
macro_rules! test_example_part_2 {
    ($value:literal, $part:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_examples_part;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        assert_eq!(
            $value,
            (Solution {}).part_2(&read_file_examples_part(&DAY, $part))
        );
    }};
    ($value:literal) => {{
        use advent_of_code_2026::shared::Parts;
        use advent_of_code_2026::shared::solution::read_file_examples;
        use pretty_assertions::assert_eq;

        use crate::{DAY, Solution};

        assert_eq!($value, (Solution {}).part_2(&read_file_examples(&DAY)));
    }};
}
