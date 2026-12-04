const WAYPOINTS: &str = "roygbv";
const COLORS: usize = WAYPOINTS.len();

pub fn part_one(input: &str) -> u64 {
    let mut position = 0;
    let mut distance = 0;

    for target in program(input) {
        distance += step(position, target) as u64;
        position = target;
    }

    distance
}

pub fn part_two(input: &str) -> u64 {
    let mut remaining = [0usize; COLORS];
    for target in program(input) {
        remaining[target] += 1;
    }

    let mut position = 0;
    let mut distance = 0;

    while let Some(target) = furthest_available(position, &remaining) {
        remaining[target] -= 1;
        distance += step(position, target) as u64;
        position = target;
    }

    distance
}

fn program(input: &str) -> impl Iterator<Item = usize> + '_ {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|color| WAYPOINTS.find(color).expect("instructions are waypoint colors"))
}

fn step(position: usize, target: usize) -> usize {
    (target + COLORS - position - 1) % COLORS + 1
}

fn furthest_available(position: usize, remaining: &[usize; COLORS]) -> Option<usize> {
    (0..COLORS)
        .filter(|&target| remaining[target] > 0)
        .max_by_key(|&target| step(position, target))
}
