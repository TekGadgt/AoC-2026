use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const EXPANSIONS: usize = 8;
const WORKSHOP: char = 'T';

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;

/// Steps between a room's middle doorways, indexed by door, or `None` where they don't connect.
type Doorways = [[Option<u64>; 4]; 4];

pub fn part_one(input: &str) -> u64 {
    fewest_steps(input, EXPANSIONS)
}

// Every deployed block, however deep, only connects through the middle doorway of each side, so each level reduces to four doorways...
pub fn fewest_steps(input: &str, expansions: usize) -> u64 {
    let rooms = rooms(input);
    let mut doorways: HashMap<char, Doorways> = rooms.iter().map(|(&name, room)| (name, mundane_doorways(&room.mundane))).collect();

    for _ in 0..=expansions {
        doorways = rooms.iter().map(|(&name, room)| (name, block_doorways(&room.template, &doorways))).collect();
    }

    doorways[&WORKSHOP][WEST][EAST].expect("the workshop's front door reaches the receiving department")
}

struct Room {
    template: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

fn rooms(input: &str) -> HashMap<char, Room> {
    input
        .split("Room \"")
        .skip(1)
        .map(|section| {
            let (name, diagrams) = section.split_once("\":").expect("rooms are headed Room \"X\":");
            let rows: Vec<Vec<char>> =
                diagrams.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| line.chars().collect()).collect();
            let size = rows[0].len();

            let room = Room { template: rows[..size].to_vec(), mundane: rows[size..].to_vec() };
            (name.chars().next().expect("room names are one character"), room)
        })
        .collect()
}

fn mundane_doorways(mundane: &[Vec<char>]) -> Doorways {
    let (size, middle) = (mundane.len(), mundane.len() / 2);
    let doors = [(0, middle), (middle, size - 1), (size - 1, middle), (middle, 0)];
    let mut doorways = [[None; 4]; 4];

    for (from, &start) in doors.iter().enumerate() {
        let mut steps = vec![vec![None; size]; size];
        steps[start.0][start.1] = Some(0);
        let mut queue = VecDeque::from([start]);

        while let Some((row, column)) = queue.pop_front() {
            let next_steps = steps[row][column].map(|taken: u64| taken + 1);

            for (next_row, next_column) in [(row.wrapping_sub(1), column), (row + 1, column), (row, column.wrapping_sub(1)), (row, column + 1)] {
                if next_row < size && next_column < size && mundane[next_row][next_column] == '.' && steps[next_row][next_column].is_none() {
                    steps[next_row][next_column] = next_steps;
                    queue.push_back((next_row, next_column));
                }
            }
        }

        for (to, &(row, column)) in doors.iter().enumerate() {
            if to != from {
                doorways[from][to] = steps[row][column];
            }
        }
    }

    doorways
}

fn block_doorways(template: &[Vec<char>], doorways: &HashMap<char, Doorways>) -> Doorways {
    let (size, middle) = (template.len(), template.len() / 2);
    let node = |row: usize, column: usize, door: usize| (row * size + column) * 4 + door;

    let mut paths: Vec<Vec<(usize, u64)>> = vec![Vec::new(); size * size * 4];
    for row in 0..size {
        for column in 0..size {
            let inside = &doorways[&template[row][column]];
            for (from, reachable) in inside.iter().enumerate() {
                for (to, steps) in reachable.iter().enumerate() {
                    if let Some(steps) = steps {
                        paths[node(row, column, from)].push((node(row, column, to), *steps));
                    }
                }
            }

            if column + 1 < size {
                paths[node(row, column, EAST)].push((node(row, column + 1, WEST), 1));
                paths[node(row, column + 1, WEST)].push((node(row, column, EAST), 1));
            }
            if row + 1 < size {
                paths[node(row, column, SOUTH)].push((node(row + 1, column, NORTH), 1));
                paths[node(row + 1, column, NORTH)].push((node(row, column, SOUTH), 1));
            }
        }
    }

    let edge = |side: usize, index: usize| match side {
        NORTH => node(0, index, NORTH),
        EAST => node(index, size - 1, EAST),
        SOUTH => node(size - 1, index, SOUTH),
        _ => node(index, 0, WEST),
    };
    let edges: Vec<usize> = (0..4).flat_map(|side| (0..size).map(move |index| edge(side, index))).collect();
    let middles: Vec<usize> = (0..4).map(|side| edge(side, middle)).collect();

    for side in 0..4 {
        for index in (0..size).filter(|&index| index != middle) {
            let start = edge(side, index);
            let steps = shortest_steps(&paths, start);

            assert!(
                edges.iter().all(|&other| other == start || steps[other].is_none()),
                "a block connects through a doorway other than the middle of its side"
            );
        }
    }

    let mut block = [[None; 4]; 4];
    for (from, &start) in middles.iter().enumerate() {
        let steps = shortest_steps(&paths, start);

        for (to, &end) in middles.iter().enumerate() {
            if to != from {
                block[from][to] = steps[end];
            }
        }
    }

    block
}

fn shortest_steps(paths: &[Vec<(usize, u64)>], start: usize) -> Vec<Option<u64>> {
    let mut steps = vec![None; paths.len()];
    steps[start] = Some(0);
    let mut frontier = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((taken, node))) = frontier.pop() {
        if steps[node].is_some_and(|known| taken > known) {
            continue;
        }

        for &(next, length) in &paths[node] {
            if steps[next].is_none_or(|known| taken + length < known) {
                steps[next] = Some(taken + length);
                frontier.push(Reverse((taken + length, next)));
            }
        }
    }

    steps
}
