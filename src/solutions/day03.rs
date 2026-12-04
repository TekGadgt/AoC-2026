use std::collections::HashSet;

type Tree = (i64, i64);

pub fn part_one(input: &str) -> usize {
    let trees = trees(input);

    trees
        .iter()
        .flat_map(|&left| trees.iter().map(move |&right| (left, right)))
        .filter(|&((x1, y1), (x2, y2))| y1 == y2 && x2 > x1)
        .filter(|&(corner, next)| is_square(&trees, corner, next))
        .count()
}

pub fn part_two(input: &str) -> usize {
    let trees = trees(input);

    trees
        .iter()
        .flat_map(|&corner| trees.iter().map(move |&next| (corner, next)))
        .filter(|&((x1, y1), (x2, y2))| x2 > x1 && y2 >= y1)
        .filter(|&(corner, next)| is_square(&trees, corner, next))
        .count()
}

fn trees(input: &str) -> HashSet<Tree> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, cell)| cell == '#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect()
}

// Each square has exactly one side running rightward and not upward, so measuring from it counts every square once...
fn is_square(trees: &HashSet<Tree>, (x1, y1): Tree, (x2, y2): Tree) -> bool {
    let (dx, dy) = (x2 - x1, y2 - y1);

    trees.contains(&(x1 - dy, y1 + dx)) && trees.contains(&(x2 - dy, y2 + dx))
}
