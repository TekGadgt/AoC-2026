use std::collections::{HashMap, HashSet};

type Point = (i64, i64);

enum Rule<'a> {
    At(&'a str, Point),
    Offset(&'a str, Point, &'a str),
    Between(&'a str, &'a str, &'a str),
}

pub fn part_one(input: &str) -> String {
    locate(input, "SHOVEL")
}

pub fn part_two(input: &str) -> String {
    locate(input, "X")
}

fn locate(input: &str, name: &str) -> String {
    let rules = rules(input);
    let known = solve(&rules);

    let (x, y) = match known.get(name) {
        Some(&point) => point,
        None => solve_jointly(&rules, &known, name).unwrap_or_else(|| panic!("the instructions don't pin down {name}")),
    };

    format!("{x},{y}")
}

fn rules(input: &str) -> Vec<Rule<'_>> {
    input.lines().map(str::trim).filter(|line| !line.is_empty()).map(Rule::parse).collect()
}

// Rules hold in every direction, so each pass learns whatever any rule can now reveal until nothing changes...
fn solve<'a>(rules: &[Rule<'a>]) -> HashMap<&'a str, Point> {
    let mut known = HashMap::new();

    loop {
        let before = known.len();

        for rule in rules {
            rule.apply(&mut known);
        }

        if known.len() == before {
            return known;
        }
    }
}

impl<'a> Rule<'a> {
    fn parse(line: &'a str) -> Self {
        let (name, description) = line.split_once(" is ").expect("each line describes a location");

        if let Some(coordinates) = description.strip_prefix("at ") {
            Self::At(name, point(coordinates))
        } else if let Some(others) = description.strip_prefix("between ") {
            let (first, second) = others.split_once(" and ").expect("between names two locations");

            Self::Between(name, first, second)
        } else {
            let (offset, origin) = description.split_once(" from ").expect("unknown location instruction");

            Self::Offset(name, point(offset), origin)
        }
    }

    fn apply(&self, known: &mut HashMap<&'a str, Point>) {
        match *self {
            Self::At(name, at) => learn(known, name, at),
            Self::Offset(name, (dx, dy), origin) => match (known.get(name).copied(), known.get(origin).copied()) {
                (_, Some((x, y))) => learn(known, name, (x + dx, y + dy)),
                (Some((x, y)), None) => learn(known, origin, (x - dx, y - dy)),
                (None, None) => {}
            },
            Self::Between(middle, first, second) => {
                match (known.get(middle).copied(), known.get(first).copied(), known.get(second).copied()) {
                    (_, Some(a), Some(b)) => learn(known, middle, halfway(a, b)),
                    (Some(m), Some(a), None) => learn(known, second, (2 * m.0 - a.0, 2 * m.1 - a.1)),
                    (Some(m), None, Some(b)) => learn(known, first, (2 * m.0 - b.0, 2 * m.1 - b.1)),
                    _ => {}
                }
            }
        }
    }
}

fn learn<'a>(known: &mut HashMap<&'a str, Point>, name: &'a str, at: Point) {
    let existing = *known.entry(name).or_insert(at);

    assert_eq!(existing, at, "the instructions disagree about where {name} is");
}

fn halfway((x1, y1): Point, (x2, y2): Point) -> Point {
    assert!((x1 + x2) % 2 == 0 && (y1 + y2) % 2 == 0, "halfway points land on whole coordinates");

    ((x1 + x2) / 2, (y1 + y2) / 2)
}

fn point(text: &str) -> Point {
    let (x, y) = text.split_once(',').expect("coordinates are x,y");
    let coordinate = |value: &str| value.trim().parse().expect("coordinates are numbers");

    (coordinate(x), coordinate(y))
}

const PRIME: u64 = (1 << 61) - 1;

struct Equation<'a> {
    terms: Vec<(&'a str, i64)>,
    total: Point,
}

// Some locations are only pinned down by several rules together, so the rest become linear equations solved exactly modulo a large prime...
fn solve_jointly<'a>(rules: &[Rule<'a>], known: &HashMap<&'a str, Point>, target: &str) -> Option<Point> {
    let equations = connected_to(target, rules.iter().filter_map(|rule| rule.equation(known)).collect());
    let unknowns: Vec<&str> = equations
        .iter()
        .flat_map(|equation| equation.terms.iter().map(|&(name, _)| name))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let column: HashMap<&str, usize> = unknowns.iter().enumerate().map(|(index, &name)| (name, index)).collect();
    let width = unknowns.len();

    let mut rows: Vec<Vec<u64>> = equations
        .iter()
        .map(|equation| {
            let mut row = vec![0; width + 2];
            for &(name, coefficient) in &equation.terms {
                row[column[name]] = add(row[column[name]], modular(coefficient));
            }
            row[width] = modular(equation.total.0);
            row[width + 1] = modular(equation.total.1);
            row
        })
        .collect();

    let target_column = *column.get(target)?;
    let mut pivot_row = 0;

    for col in 0..width {
        let Some(found) = (pivot_row..rows.len()).find(|&row| rows[row][col] != 0) else {
            continue;
        };
        rows.swap(pivot_row, found);

        let inverse = power(rows[pivot_row][col], PRIME - 2);
        for value in rows[pivot_row].iter_mut() {
            *value = multiply(*value, inverse);
        }

        let pivot = rows[pivot_row].clone();
        for (index, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if index != pivot_row && factor != 0 {
                for (value, &above) in row.iter_mut().zip(&pivot) {
                    *value = add(*value, PRIME - multiply(factor, above));
                }
            }
        }

        pivot_row += 1;
    }

    assert!(
        rows[pivot_row..].iter().all(|row| row[width] == 0 && row[width + 1] == 0),
        "the instructions contradict each other"
    );

    let row = rows[..pivot_row].iter().find(|row| row[target_column] == 1)?;
    let determined = (0..width).all(|col| col == target_column || row[col] == 0);

    determined.then(|| (signed(row[width]), signed(row[width + 1])))
}

fn connected_to<'a>(target: &str, equations: Vec<Equation<'a>>) -> Vec<Equation<'a>> {
    let mut reached: HashSet<&str> = HashSet::from([target]);
    let mut included = vec![false; equations.len()];

    loop {
        let before = reached.len();

        for (index, equation) in equations.iter().enumerate() {
            if !included[index] && equation.terms.iter().any(|(name, _)| reached.contains(name)) {
                included[index] = true;
                reached.extend(equation.terms.iter().map(|&(name, _)| name));
            }
        }

        if reached.len() == before {
            break;
        }
    }

    equations.into_iter().zip(included).filter(|(_, included)| *included).map(|(equation, _)| equation).collect()
}

impl<'a> Rule<'a> {
    fn equation(&self, known: &HashMap<&'a str, Point>) -> Option<Equation<'a>> {
        let (terms, total): (Vec<(&'a str, i64)>, Point) = match *self {
            Self::At(name, at) => (vec![(name, 1)], at),
            Self::Offset(name, offset, origin) => (vec![(name, 1), (origin, -1)], offset),
            Self::Between(middle, first, second) => (vec![(middle, 2), (first, -1), (second, -1)], (0, 0)),
        };

        let mut equation = Equation { terms: Vec::new(), total };
        for (name, coefficient) in terms {
            match known.get(name) {
                Some(&(x, y)) => {
                    equation.total.0 -= coefficient * x;
                    equation.total.1 -= coefficient * y;
                }
                None => equation.terms.push((name, coefficient)),
            }
        }

        (!equation.terms.is_empty()).then_some(equation)
    }
}

fn modular(value: i64) -> u64 {
    value.rem_euclid(PRIME as i64) as u64
}

fn signed(value: u64) -> i64 {
    if value > PRIME / 2 { value as i64 - PRIME as i64 } else { value as i64 }
}

fn add(a: u64, b: u64) -> u64 {
    (a + b) % PRIME
}

fn multiply(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % PRIME as u128) as u64
}

fn power(mut base: u64, mut exponent: u64) -> u64 {
    let mut result = 1;

    while exponent > 0 {
        if exponent & 1 == 1 {
            result = multiply(result, base);
        }
        base = multiply(base, base);
        exponent >>= 1;
    }

    result
}
