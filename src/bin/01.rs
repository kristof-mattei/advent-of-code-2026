use std::cmp::Reverse;

use advent_of_code_2026::shared::{PartSolution, Parts};
use hashbrown::HashMap;

advent_of_code_2026::solution!(16_309_368_u32, 60_294_190_u32);

fn parse_input(input: &str) -> HashMap<u32, usize /* count */> {
    let mut map = HashMap::new();

    for i in input.trim().lines() {
        let i: u32 = i.parse().unwrap();

        map.entry(i).and_modify(|v| *v += 1).or_insert(1);
    }

    map
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let parsed = parse_input(input);

        let mut ascending: Vec<_> = parsed.iter().map(|(&k, &v)| (k, v)).collect();

        ascending.sort_by_key(|a| a.1);

        (ascending.pop().unwrap().0 * ascending.pop().unwrap().0 * ascending.pop().unwrap().0)
            .into()
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let parsed = parse_input(input);

        let mut descending: Vec<_> = parsed.iter().map(|(&k, &v)| (k, v)).collect();

        descending.sort_by_key(|a| Reverse(a.1));

        (descending.pop().unwrap().0 * descending.pop().unwrap().0 * descending.pop().unwrap().0)
            .into()
    }
}

#[cfg(test)]
mod test {
    mod part_1 {
        use advent_of_code_2026::{test_example_part_1, test_part_1};

        #[test]
        fn outcome() {
            test_part_1!(16_309_368);
        }

        #[test]
        fn example() {
            test_example_part_1!(186_276);
        }
    }

    mod part_2 {
        use advent_of_code_2026::{test_example_part_2, test_part_2};

        #[test]
        fn outcome() {
            test_part_2!(60_294_190);
        }

        #[test]
        fn example() {
            test_example_part_2!(193_050);
        }
    }
}
