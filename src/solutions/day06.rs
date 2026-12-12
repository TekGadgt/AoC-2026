use std::collections::{HashMap, HashSet, VecDeque};

pub type Point = (i64, i64);
pub type Anchor = (u64, Point);

type Wiring = HashMap<u64, HashSet<u64>>;
type Layout = HashMap<u64, Point>;

const ANCHORS: [Anchor; 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const TARGET: u64 = 2026;

const ORIENTATIONS: [[[i64; 2]; 2]; 8] = [
    [[1, 0], [0, 1]],
    [[0, -1], [1, 0]],
    [[-1, 0], [0, -1]],
    [[0, 1], [-1, 0]],
    [[-1, 0], [0, 1]],
    [[1, 0], [0, -1]],
    [[0, 1], [1, 0]],
    [[0, -1], [-1, 0]],
];

pub fn part_one(input: &str) -> u64 {
    let layout = layout(&wiring(input));
    let side = layout.values().map(|&(x, _)| x).max().expect("the grid has lights");
    let middle = (side / 2, side / 2);

    *layout.iter().find(|&(_, &point)| point == middle).expect("the grid has a middle light").0
}

pub fn part_two(input: &str) -> String {
    let (x, y) = position(input, &ANCHORS, TARGET);

    format!("{x},{y}")
}

pub fn position(input: &str, anchors: &[Anchor; 3], light: u64) -> Point {
    let layout = layout(&wiring(input));

    let placements: Vec<Placement> = ORIENTATIONS
        .iter()
        .filter_map(|&orientation| Placement::fitting(&layout, anchors, orientation))
        .collect();
    assert_eq!(placements.len(), 1, "exactly one orientation lines up the anchor lights");

    placements[0].place(layout[&light])
}

fn wiring(input: &str) -> Wiring {
    let mut wiring = Wiring::new();

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (light, others) = line.split_once('-').expect("each line names a light and its connections");
        let light = id(light);

        for other in others.split(',').map(id) {
            wiring.entry(light).or_default().insert(other);
            wiring.entry(other).or_default().insert(light);
        }
    }

    wiring
}

fn id(text: &str) -> u64 {
    text.trim().parse().expect("light IDs are numbers")
}

// A light's distances to two neighboring corners pin down its column and row...
fn layout(wiring: &Wiring) -> Layout {
    let corners: Vec<u64> = wiring.iter().filter(|(_, wires)| wires.len() == 2).map(|(&light, _)| light).collect();
    assert_eq!(corners.len(), 4, "a square grid has four corners");

    let from_origin = distances_from(wiring, corners[0]);
    let (side, neighbor) = corners[1..].iter().map(|corner| (from_origin[corner], *corner)).min().unwrap();
    let from_neighbor = distances_from(wiring, neighbor);

    wiring
        .keys()
        .map(|light| {
            let (to_origin, to_neighbor) = (from_origin[light] as i64, from_neighbor[light] as i64);
            let x = (to_origin - to_neighbor + side as i64) / 2;

            (*light, (x, to_origin - x))
        })
        .collect()
}

fn distances_from(wiring: &Wiring, start: u64) -> HashMap<u64, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(light) = queue.pop_front() {
        let distance = distances[&light] + 1;

        for &next in &wiring[&light] {
            distances.entry(next).or_insert_with(|| {
                queue.push_back(next);
                distance
            });
        }
    }

    distances
}

struct Placement {
    orientation: [[i64; 2]; 2],
    spacing: i64,
    offset: Point,
}

impl Placement {
    fn fitting(layout: &Layout, anchors: &[Anchor; 3], orientation: [[i64; 2]; 2]) -> Option<Self> {
        let turned = |light: u64| turn(orientation, layout[&light]);
        let [(first, first_at), (second, second_at), (third, third_at)] = *anchors;

        let (local, world) = (minus(turned(second), turned(first)), minus(second_at, first_at));
        let spacing = if local.0 != 0 { world.0 / local.0 } else { world.1 / local.1 };

        if spacing <= 0 || (local.0 * spacing, local.1 * spacing) != world {
            return None;
        }

        let start = turned(first);
        let placement = Self {
            orientation,
            spacing,
            offset: minus(first_at, (start.0 * spacing, start.1 * spacing)),
        };

        (placement.place(layout[&third]) == third_at).then_some(placement)
    }

    fn place(&self, point: Point) -> Point {
        let (x, y) = turn(self.orientation, point);

        (x * self.spacing + self.offset.0, y * self.spacing + self.offset.1)
    }
}

fn turn([[a, b], [c, d]]: [[i64; 2]; 2], (x, y): Point) -> Point {
    (a * x + b * y, c * x + d * y)
}

fn minus((ax, ay): Point, (bx, by): Point) -> Point {
    (ax - bx, ay - by)
}
