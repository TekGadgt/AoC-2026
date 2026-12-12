use std::collections::HashSet;

const PRESSES: usize = 3;
const SCREEN_LIMIT: u128 = 9999;

enum Button {
    Append(String),
    Multiply(u128),
    Divide(u128),
    Replace(String, String),
    Octal,
    Backspace,
}

pub fn part_one(input: &str) -> u128 {
    let reachable = explore(&buttons(input), PRESSES, |button, display| {
        Some(button.press(display).expect("display overflowed"))
    });

    reachable.iter().sum()
}

pub fn part_two(input: &str) -> u128 {
    let reachable = explore(&buttons(input), usize::MAX, |button, display| {
        button.press(display).filter(|&next| next <= SCREEN_LIMIT)
    });

    reachable.iter().sum()
}

fn explore(buttons: &[Button], presses: usize, press: impl Fn(&Button, u128) -> Option<u128>) -> HashSet<u128> {
    let mut reachable = HashSet::from([0]);
    let mut frontier = reachable.clone();

    let press = &press;

    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&display| buttons.iter().filter_map(move |button| press(button, display)))
            .filter(|display| !reachable.contains(display))
            .collect();

        if frontier.is_empty() {
            break;
        }

        reachable.extend(&frontier);
    }

    reachable
}

fn buttons(input: &str) -> Vec<Button> {
    input
        .split('[')
        .skip(1)
        .map(|label| Button::parse(label.split(']').next().expect("buttons are bracketed")))
        .collect()
}

impl Button {
    fn parse(label: &str) -> Self {
        let number = |text: &str| text.parse().unwrap_or_else(|_| panic!("unknown button [{label}]"));

        if label == "oct" {
            Self::Octal
        } else if label == "bksp" {
            Self::Backspace
        } else if let Some(factor) = label.strip_prefix('*') {
            Self::Multiply(number(factor))
        } else if let Some(divisor) = label.strip_prefix('/') {
            Self::Divide(number(divisor))
        } else if let Some((from, to)) = label.split_once("->") {
            Self::Replace(from.to_owned(), to.to_owned())
        } else {
            number(label);
            Self::Append(label.to_owned())
        }
    }

    fn press(&self, display: u128) -> Option<u128> {
        match self {
            Self::Append(digits) if display == 0 => digits_to_number(digits),
            Self::Append(digits) => digits_to_number(&format!("{display}{digits}")),
            Self::Multiply(factor) => display.checked_mul(*factor),
            Self::Divide(divisor) => display.checked_div(*divisor),
            Self::Replace(from, to) => digits_to_number(&display.to_string().replace(from, to)),
            Self::Octal => digits_to_number(&format!("{display:o}")),
            Self::Backspace => Some(display / 10),
        }
    }
}

fn digits_to_number(digits: &str) -> Option<u128> {
    digits.parse().ok()
}
