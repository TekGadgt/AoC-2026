const PROTOCOL_CHANGE: u128 = 100_000_000_000_000;

pub fn part_one(input: &str) -> String {
    password(input, 0)
}

pub fn part_two(input: &str) -> String {
    password(input, PROTOCOL_CHANGE)
}

fn password(input: &str, shift: u128) -> String {
    let seed = field(input, "Seed").to_owned();
    let start: u128 = field(input, "Password start").parse::<u128>().expect("the start is a number") + shift;
    let length: u128 = field(input, "Password length").parse().expect("the length is a number");

    (start - 1..start - 1 + length).map(|position| letter_at(&seed, position)).collect()
}

// Each step's letters were copied from earlier in the string, so any position can be traced back to the seed...
pub fn letter_at(seed: &str, mut position: u128) -> char {
    let seed_length = seed.len() as u128;

    while position >= seed_length {
        let step = step_writing(seed_length, position);
        let written_from = length_after(seed_length, step - 1);

        position = (step - 1) + (step - 1 - (position - written_from));
    }

    seed.as_bytes()[position as usize] as char
}

fn field<'a>(input: &'a str, label: &str) -> &'a str {
    input
        .lines()
        .find_map(|line| line.trim().strip_prefix(label)?.strip_prefix(':'))
        .unwrap_or_else(|| panic!("the input gives a {label}"))
        .trim()
}

fn length_after(seed_length: u128, steps: u128) -> u128 {
    seed_length + steps * (steps + 1) / 2
}

fn step_writing(seed_length: u128, position: u128) -> u128 {
    let (mut low, mut high) = (1, 1);
    while length_after(seed_length, high) <= position {
        high *= 2;
    }

    while low < high {
        let middle = (low + high) / 2;
        if length_after(seed_length, middle) <= position {
            low = middle + 1;
        } else {
            high = middle;
        }
    }

    low
}
