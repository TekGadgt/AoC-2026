const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

const SHAPES: [(char, u8, u64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];

const ALL_SHAPES: u8 = 0b11_1111;

struct Board {
    width: usize,
    height: usize,
    tiles: Vec<Option<u8>>,
}

pub fn part_one(input: &str) -> u64 {
    let board = Board::deduced(input);

    board
        .tiles
        .iter()
        .enumerate()
        .filter_map(|(index, candidates)| {
            let shape = single_shape((*candidates)?)?;
            let (row, column) = (index / board.width, index % board.width);

            Some(SHAPES[shape].2 * (1 + row as u64 + 1000 * column as u64))
        })
        .sum()
}

pub fn repair(input: &str) -> String {
    let board = Board::deduced(input);

    board
        .tiles
        .chunks(board.width)
        .map(|row| {
            row.iter()
                .map(|candidates| match candidates {
                    None => '#',
                    Some(candidates) => single_shape(*candidates).map_or('.', |shape| SHAPES[shape].0),
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn single_shape(candidates: u8) -> Option<usize> {
    (candidates.count_ones() == 1).then(|| candidates.trailing_zeros() as usize)
}

impl Board {
    fn deduced(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let tiles = rows
            .iter()
            .flat_map(|row| row.chars())
            .map(|tile| match tile {
                '#' => None,
                '.' => Some(ALL_SHAPES),
                shape => Some(1 << SHAPES.iter().position(|&(symbol, ..)| symbol == shape).expect("unknown tile")),
            })
            .collect();

        let mut board = Self { width: rows[0].len(), height: rows.len(), tiles };
        while board.narrow() {}

        board
    }

    fn narrow(&mut self) -> bool {
        let mut changed = false;

        for index in 0..self.tiles.len() {
            let Some(candidates) = self.tiles[index] else { continue };

            let narrowed = (0..SHAPES.len())
                .filter(|&shape| candidates & (1 << shape) != 0)
                .filter(|&shape| self.fits(index, SHAPES[shape].1))
                .fold(0, |narrowed, shape| narrowed | (1 << shape));

            assert!(narrowed != 0, "the mainboard's traces contradict each other");

            if narrowed != candidates {
                self.tiles[index] = Some(narrowed);
                changed = true;
            }
        }

        changed
    }

    fn fits(&self, index: usize, connections: u8) -> bool {
        [UP, RIGHT, DOWN, LEFT].into_iter().all(|direction| {
            let wanted = connections & direction != 0;
            let reachable = self.neighbor(index, direction).and_then(|neighbor| self.tiles[neighbor]);

            match reachable {
                None => !wanted,
                Some(candidates) => (0..SHAPES.len())
                    .filter(|&shape| candidates & (1 << shape) != 0)
                    .any(|shape| (SHAPES[shape].1 & opposite(direction) != 0) == wanted),
            }
        })
    }

    fn neighbor(&self, index: usize, direction: u8) -> Option<usize> {
        let (row, column) = (index / self.width, index % self.width);

        match direction {
            UP if row > 0 => Some(index - self.width),
            DOWN if row + 1 < self.height => Some(index + self.width),
            LEFT if column > 0 => Some(index - 1),
            RIGHT if column + 1 < self.width => Some(index + 1),
            _ => None,
        }
    }
}

fn opposite(direction: u8) -> u8 {
    match direction {
        UP => DOWN,
        DOWN => UP,
        LEFT => RIGHT,
        _ => LEFT,
    }
}

pub fn part_two(input: &str) -> u64 {
    let circuit = Circuit::solved(input);

    (0..circuit.open.len())
        .filter(|&cell| circuit.open[cell])
        .map(|cell| {
            let (row, column) = (cell / circuit.width, cell % circuit.width);

            SHAPES[circuit.shape(cell)].2 * (1 + row as u64 + 1000 * column as u64)
        })
        .sum()
}

pub fn complete(input: &str) -> String {
    let circuit = Circuit::solved(input);

    (0..circuit.height)
        .map(|row| {
            (0..circuit.width)
                .map(|column| row * circuit.width + column)
                .map(|cell| if circuit.open[cell] { SHAPES[circuit.shape(cell)].0 } else { '#' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Copy, PartialEq)]
enum Wire {
    Unknown,
    On,
    Off,
}

#[derive(Clone)]
struct Circuit {
    width: usize,
    height: usize,
    open: Vec<bool>,
    wires: Vec<Wire>,
    degree: Vec<u8>,
    partner: Vec<usize>,
    wired: usize,
    traces: usize,
    pending: Vec<usize>,
}

impl Circuit {
    fn solved(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let (width, height) = (rows[0].len(), rows.len());
        let tiles: Vec<char> = rows.iter().flat_map(|row| row.chars()).collect();
        let open: Vec<bool> = tiles.iter().map(|&tile| tile != '#').collect();

        let mut circuit = Self {
            width,
            height,
            traces: open.iter().filter(|&&open| open).count(),
            wires: vec![Wire::Unknown; tiles.len() * 2],
            degree: vec![0; tiles.len()],
            partner: (0..tiles.len()).collect(),
            wired: 0,
            pending: (0..tiles.len()).collect(),
            open,
        };

        for (cell, &tile) in tiles.iter().enumerate() {
            let Some(&(_, connections, _)) = SHAPES.iter().find(|&&(symbol, ..)| symbol == tile) else { continue };

            for direction in [UP, RIGHT, DOWN, LEFT] {
                let fixed = match circuit.wire(cell, direction) {
                    Some((wire, neighbor)) if connections & direction != 0 => circuit.connect(wire, cell, neighbor),
                    Some((wire, _)) => circuit.cut(wire),
                    None => connections & direction == 0,
                };
                assert!(fixed, "the mainboard's drawn traces contradict each other");
            }
        }

        circuit.search().expect("the traces can form a single closed loop")
    }

    // Guesses go on an explicit stack so a long search can't overflow the call stack...
    fn search(self) -> Option<Self> {
        let mut guesses = vec![self];

        while let Some(mut circuit) = guesses.pop() {
            if !circuit.propagate() {
                continue;
            }

            let Some(cell) = circuit.branch_point() else {
                if circuit.wired == circuit.traces {
                    return Some(circuit);
                }
                continue;
            };

            for (wire, neighbor) in circuit.unknown_wires(cell) {
                let mut guess = circuit.clone();
                if guess.connect(wire, cell, neighbor) {
                    guesses.push(guess);
                }
            }
        }

        None
    }

    fn propagate(&mut self) -> bool {
        while let Some(cell) = self.pending.pop() {
            if self.open[cell] && !self.settle(cell) {
                return false;
            }
        }

        true
    }

    fn settle(&mut self, cell: usize) -> bool {
        let unknown = self.unknown_wires(cell);
        let degree = self.degree[cell] as usize;

        if degree + unknown.len() < 2 {
            return false;
        }

        if degree == 2 {
            return unknown.iter().all(|&(wire, _)| self.cut(wire));
        }

        if degree + unknown.len() == 2 {
            return unknown.iter().all(|&(wire, neighbor)| self.connect(wire, cell, neighbor));
        }

        let end = self.partner[cell];
        if degree == 1
            && self.wired + 1 < self.traces
            && let Some(&(wire, _)) = unknown.iter().find(|&&(_, neighbor)| neighbor == end)
        {
            return self.cut(wire);
        }

        true
    }

    fn connect(&mut self, wire: usize, from: usize, to: usize) -> bool {
        match self.wires[wire] {
            Wire::On => return true,
            Wire::Off => return false,
            Wire::Unknown => {}
        }

        if self.degree[from] >= 2 || self.degree[to] >= 2 {
            return false;
        }

        let (from_end, to_end) = (self.partner[from], self.partner[to]);
        let closes_loop = from_end == to;
        if closes_loop && self.wired + 1 != self.traces {
            return false;
        }

        self.wires[wire] = Wire::On;
        self.degree[from] += 1;
        self.degree[to] += 1;
        self.wired += 1;

        if !closes_loop {
            self.partner[from_end] = to_end;
            self.partner[to_end] = from_end;
            self.pending.extend([from_end, to_end]);
        }
        self.pending.extend([from, to]);

        true
    }

    fn cut(&mut self, wire: usize) -> bool {
        match self.wires[wire] {
            Wire::On => return false,
            Wire::Off => return true,
            Wire::Unknown => {}
        }

        self.wires[wire] = Wire::Off;
        let cell = wire / 2;
        let neighbor = if wire.is_multiple_of(2) { cell + 1 } else { cell + self.width };
        self.pending.extend([cell, neighbor]);

        true
    }

    fn branch_point(&self) -> Option<usize> {
        (0..self.open.len())
            .filter(|&cell| self.open[cell] && self.degree[cell] < 2)
            .min_by_key(|&cell| (self.degree[cell] != 1, self.unknown_wires(cell).len()))
    }

    fn unknown_wires(&self, cell: usize) -> Vec<(usize, usize)> {
        [UP, RIGHT, DOWN, LEFT]
            .into_iter()
            .filter_map(|direction| self.wire(cell, direction))
            .filter(|&(wire, _)| self.wires[wire] == Wire::Unknown)
            .collect()
    }

    fn wire(&self, cell: usize, direction: u8) -> Option<(usize, usize)> {
        let (row, column) = (cell / self.width, cell % self.width);

        let (wire, neighbor) = match direction {
            RIGHT if column + 1 < self.width => (cell * 2, cell + 1),
            DOWN if row + 1 < self.height => (cell * 2 + 1, cell + self.width),
            LEFT if column > 0 => ((cell - 1) * 2, cell - 1),
            UP if row > 0 => ((cell - self.width) * 2 + 1, cell - self.width),
            _ => return None,
        };

        self.open[neighbor].then_some((wire, neighbor))
    }

    fn shape(&self, cell: usize) -> usize {
        let connections = [UP, RIGHT, DOWN, LEFT]
            .into_iter()
            .filter(|&direction| self.wire(cell, direction).is_some_and(|(wire, _)| self.wires[wire] == Wire::On))
            .fold(0, |connections, direction| connections | direction);

        SHAPES.iter().position(|&(_, shape, _)| shape == connections).expect("every trace has two connections")
    }
}
