const ITEM: i128 = 2026;

pub enum Operation {
    Add(i128),
    SubtractFrom(i128),
}

pub enum Condition {
    Always,
    Below(i128),
    Above(i128),
}

pub struct Instruction {
    operation: Operation,
    condition: Condition,
}

pub fn part_one(input: &str) -> i128 {
    run(&program(input), ITEM)
}

pub fn part_two(input: &str) -> i128 {
    locations_of(&program(input), ITEM).iter().map(|(low, high)| high - low + 1).sum()
}

/// Every location producing `item`, as inclusive ranges, found by running the program backwards.
pub fn locations_of(program: &[Instruction], item: i128) -> Vec<(i128, i128)> {
    program.iter().rev().fold(vec![(item, item)], |after, instruction| instruction.undo(&after))
}

pub fn run(program: &[Instruction], item: i128) -> i128 {
    program.iter().fold(item, |acc, instruction| instruction.apply(acc))
}

pub fn program(input: &str) -> Vec<Instruction> {
    input.lines().map(str::trim).filter(|line| !line.is_empty()).map(Instruction::parse).collect()
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let line = line.strip_prefix("acc = ").expect("instructions assign to acc");
        let (expression, condition) = match line.split_once(" if acc ") {
            Some((expression, condition)) => (expression, Condition::parse(condition)),
            None => (line, Condition::Always),
        };

        let operation = if let Some(amount) = expression.strip_prefix("acc + ") {
            Operation::Add(number(amount))
        } else if let Some(amount) = expression.strip_suffix(" - acc") {
            Operation::SubtractFrom(number(amount))
        } else {
            panic!("unknown instruction: {expression}")
        };

        Self { operation, condition }
    }

    fn undo(&self, after: &[(i128, i128)]) -> Vec<(i128, i128)> {
        let (runs, skips) = self.condition.split();
        let undone = after.iter().map(|&(low, high)| match self.operation {
            Operation::Add(amount) => (low - amount, high - amount),
            Operation::SubtractFrom(amount) => (amount - high, amount - low),
        });

        let ran = undone.filter_map(|range| overlap(range, runs));
        let skipped = after.iter().filter_map(|&range| skips.and_then(|skips| overlap(range, skips)));

        merged(ran.chain(skipped).collect())
    }

    fn apply(&self, acc: i128) -> i128 {
        let runs = match self.condition {
            Condition::Always => true,
            Condition::Below(limit) => acc < limit,
            Condition::Above(limit) => acc > limit,
        };

        match (runs, &self.operation) {
            (false, _) => acc,
            (true, Operation::Add(amount)) => acc + amount,
            (true, Operation::SubtractFrom(amount)) => amount - acc,
        }
    }
}

impl Condition {
    fn split(&self) -> ((i128, i128), Option<(i128, i128)>) {
        match *self {
            Self::Always => ((i128::MIN, i128::MAX), None),
            Self::Below(limit) => ((i128::MIN, limit - 1), Some((limit, i128::MAX))),
            Self::Above(limit) => ((limit + 1, i128::MAX), Some((i128::MIN, limit))),
        }
    }

    fn parse(text: &str) -> Self {
        if let Some(limit) = text.strip_prefix("< ") {
            Self::Below(number(limit))
        } else if let Some(limit) = text.strip_prefix("> ") {
            Self::Above(number(limit))
        } else {
            panic!("unknown condition: {text}")
        }
    }
}

fn overlap((low, high): (i128, i128), (from, to): (i128, i128)) -> Option<(i128, i128)> {
    let (low, high) = (low.max(from), high.min(to));

    (low <= high).then_some((low, high))
}

fn merged(mut ranges: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    ranges.sort_unstable();
    let mut merged: Vec<(i128, i128)> = Vec::with_capacity(ranges.len());

    for (low, high) in ranges {
        match merged.last_mut() {
            Some((_, last_high)) if low <= *last_high + 1 => *last_high = (*last_high).max(high),
            _ => merged.push((low, high)),
        }
    }

    merged
}

fn number(text: &str) -> i128 {
    text.trim().parse().expect("instruction values are numbers")
}
