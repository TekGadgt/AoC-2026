use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const UNREACHABLE: i64 = i64::MAX / 4;

pub fn part_one(input: &str) -> u128 {
    regions(input).map(|region| fewest_instructions(&region) as u128).product()
}

pub fn part_two(input: &str) -> u128 {
    regions(input).map(|region| fewest_broadcasts(&region) as u128).product()
}

pub fn fewest_broadcasts(region: &str) -> u64 {
    let grid: Vec<Vec<char>> = region.lines().map(|line| line.trim().chars().collect()).collect();
    let mut robots: Vec<Area> = Vec::new();

    // Robots in identical areas from identical starts move in lockstep, so one of them stands for all...
    for start in grid
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| cells.iter().enumerate().filter(|&(_, &cell)| cell == '@').map(move |(column, _)| (row, column)))
    {
        let area = Area::around(&grid, start);
        if !robots.contains(&area) {
            robots.push(area);
        }
    }

    let bits: Vec<u32> = robots.iter().map(|area| usize::BITS - (area.moves.len() - 1).leading_zeros()).collect();
    assert!(bits.iter().sum::<u32>() <= 128, "the group's positions fit in 128 bits");

    let pack = |positions: &[usize]| {
        positions.iter().zip(&bits).fold(0u128, |packed, (&position, &width)| (packed << width) | position as u128)
    };
    let unpack = |mut packed: u128| {
        let mut positions = vec![0; bits.len()];
        for (slot, &width) in positions.iter_mut().zip(&bits).rev() {
            *slot = (packed & ((1u128 << width) - 1)) as usize;
            packed >>= width;
        }
        positions
    };

    // Each broadcast moves a robot at most one tile, so the furthest robot's walk is a lower bound...
    let remaining = |positions: &[usize]| {
        robots.iter().zip(positions).map(|(area, &position)| area.to_shelter[position]).max().unwrap_or(0)
    };

    let start = vec![0; robots.len()];
    let mut fewest = HashMap::from([(pack(&start), 0)]);
    let mut frontier = BinaryHeap::from([Reverse((remaining(&start), 0, pack(&start)))]);

    while let Some(Reverse((_, broadcasts, packed))) = frontier.pop() {
        if fewest[&packed] < broadcasts {
            continue;
        }

        let positions = unpack(packed);
        if robots.iter().zip(&positions).all(|(area, &position)| area.sheltered[position]) {
            return broadcasts;
        }

        for direction in 0..4 {
            let moved: Vec<usize> = robots.iter().zip(&positions).map(|(area, &position)| area.moves[position][direction]).collect();
            let next = pack(&moved);

            if fewest.get(&next).is_none_or(|&known| broadcasts + 1 < known) {
                fewest.insert(next, broadcasts + 1);
                frontier.push(Reverse((broadcasts + 1 + remaining(&moved), broadcasts + 1, next)));
            }
        }
    }

    panic!("the robots can never all be sheltered at once")
}

#[derive(PartialEq)]
struct Area {
    moves: Vec<[usize; 4]>,
    sheltered: Vec<bool>,
    to_shelter: Vec<u64>,
}

impl Area {
    // Tiles are numbered in the order the robot can reach them, so the robot itself starts at tile 0...
    fn around(grid: &[Vec<char>], start: (usize, usize)) -> Self {
        let open = |(row, column): (usize, usize)| grid.get(row).and_then(|cells| cells.get(column)).is_some_and(|&cell| cell != '#');
        let mut tiles = vec![start];
        let mut number = HashMap::from([(start, 0)]);
        let mut index = 0;

        while index < tiles.len() {
            for next in steps(tiles[index]) {
                if open(next) && !number.contains_key(&next) {
                    assert!(grid[next.0][next.1] != '@', "each robot has an area to itself");
                    number.insert(next, tiles.len());
                    tiles.push(next);
                }
            }
            index += 1;
        }

        let moves: Vec<[usize; 4]> = tiles
            .iter()
            .map(|&tile| steps(tile).map(|next| number.get(&next).copied().unwrap_or(number[&tile])))
            .collect();
        let sheltered: Vec<bool> = tiles.iter().map(|&(row, column)| grid[row][column] == 'S').collect();
        let to_shelter = walks_to_shelter(&moves, &sheltered);

        Self { moves, sheltered, to_shelter }
    }
}

fn walks_to_shelter(moves: &[[usize; 4]], sheltered: &[bool]) -> Vec<u64> {
    let mut walks = vec![u64::MAX; moves.len()];
    let mut queue: VecDeque<usize> = (0..moves.len()).filter(|&tile| sheltered[tile]).collect();
    for &shelter in &queue {
        walks[shelter] = 0;
    }

    while let Some(tile) = queue.pop_front() {
        for &next in &moves[tile] {
            if walks[next] == u64::MAX {
                walks[next] = walks[tile] + 1;
                queue.push_back(next);
            }
        }
    }

    walks
}

fn steps((row, column): (usize, usize)) -> [(usize, usize); 4] {
    [(row.wrapping_sub(1), column), (row + 1, column), (row, column.wrapping_sub(1)), (row, column + 1)]
}

pub fn fewest_instructions(region: &str) -> u64 {
    let grid: Vec<Vec<char>> = region.lines().map(|line| line.trim().chars().collect()).collect();
    let find = |wanted: char| -> Vec<(usize, usize)> {
        grid.iter()
            .enumerate()
            .flat_map(|(row, cells)| cells.iter().enumerate().filter(move |&(_, &cell)| cell == wanted).map(move |(column, _)| (row, column)))
            .collect()
    };
    let (robots, shelters) = (find('@'), find('S'));
    assert!(robots.len() <= shelters.len(), "every robot needs its own shelter");

    let costs: Vec<Vec<i64>> = robots
        .iter()
        .map(|&robot| {
            let distances = distances_from(&grid, robot);
            shelters.iter().map(|&(row, column)| distances[row][column].map_or(UNREACHABLE, |steps| steps as i64)).collect()
        })
        .collect();

    let total = cheapest_assignment(&costs);
    assert!(total < UNREACHABLE, "every robot can reach a shelter");

    total as u64
}

fn regions(input: &str) -> impl Iterator<Item = String> + '_ {
    input
        .split("\n\n")
        .map(|region| region.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n"))
        .filter(|region| !region.is_empty())
}

fn distances_from(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<Option<usize>>> {
    let mut distances = vec![vec![None; grid[0].len()]; grid.len()];
    distances[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);

    while let Some((row, column)) = queue.pop_front() {
        let next_distance = distances[row][column].map(|steps| steps + 1);

        for (next_row, next_column) in [(row.wrapping_sub(1), column), (row + 1, column), (row, column.wrapping_sub(1)), (row, column + 1)] {
            let open = grid.get(next_row).and_then(|cells| cells.get(next_column)).is_some_and(|&cell| cell != '#');

            if open && distances[next_row][next_column].is_none() {
                distances[next_row][next_column] = next_distance;
                queue.push_back((next_row, next_column));
            }
        }
    }

    distances
}

// The Hungarian algorithm, matching each robot (row) to a distinct shelter (column) for the least total cost...
fn cheapest_assignment(costs: &[Vec<i64>]) -> i64 {
    let (robots, shelters) = (costs.len(), costs.first().map_or(0, Vec::len));
    let mut robot_potential = vec![0; robots + 1];
    let mut shelter_potential = vec![0; shelters + 1];
    let mut assigned = vec![0; shelters + 1];
    let mut previous = vec![0; shelters + 1];

    for robot in 1..=robots {
        assigned[0] = robot;
        let mut current = 0;
        let mut slack = vec![i64::MAX; shelters + 1];
        let mut used = vec![false; shelters + 1];

        loop {
            used[current] = true;
            let row = assigned[current];
            let (mut delta, mut next) = (i64::MAX, 0);

            for shelter in 1..=shelters {
                if used[shelter] {
                    continue;
                }

                let reduced = costs[row - 1][shelter - 1] - robot_potential[row] - shelter_potential[shelter];
                if reduced < slack[shelter] {
                    slack[shelter] = reduced;
                    previous[shelter] = current;
                }
                if slack[shelter] < delta {
                    delta = slack[shelter];
                    next = shelter;
                }
            }

            for shelter in 0..=shelters {
                if used[shelter] {
                    robot_potential[assigned[shelter]] += delta;
                    shelter_potential[shelter] -= delta;
                } else {
                    slack[shelter] -= delta;
                }
            }

            current = next;
            if assigned[current] == 0 {
                break;
            }
        }

        while current != 0 {
            let before = previous[current];
            assigned[current] = assigned[before];
            current = before;
        }
    }

    (1..=shelters).filter(|&shelter| assigned[shelter] != 0).map(|shelter| costs[assigned[shelter] - 1][shelter - 1]).sum()
}
