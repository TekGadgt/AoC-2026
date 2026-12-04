use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part_one(input: &str) -> u64 {
    let mut tallies = tally(input);
    tallies.sort_by_key(|&(id, count)| (Reverse(count), id));

    product_of_first_three(&tallies)
}

pub fn part_two(input: &str) -> u64 {
    let mut tallies = tally(input);
    tallies.sort_by_key(|&(id, count)| (count, id));

    product_of_first_three(&tallies)
}

fn tally(input: &str) -> Vec<(u64, usize)> {
    let mut tallies: HashMap<u64, usize> = HashMap::new();

    for id in input.split_whitespace() {
        *tallies.entry(id.parse().expect("container IDs are numbers")).or_default() += 1;
    }

    tallies.into_iter().collect()
}

fn product_of_first_three(tallies: &[(u64, usize)]) -> u64 {
    tallies.iter().take(3).map(|&(id, _)| id).product()
}
