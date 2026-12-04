use app::solutions::day03;

fn map(rows: &[&str]) -> String {
    rows.join("\n")
}

#[laravel::test]
fn part_one_counts_one_square_in_each_small_map() {
    assert_eq!(day03::part_one(&map(&["#...#", ".....", ".....", ".....", "#...#"])), 1);
    assert_eq!(day03::part_one(&map(&[".#..#", ".....", ".....", ".#..#", "....."])), 1);
    assert_eq!(day03::part_one(&map(&[".....", ".....", ".##..", ".##..", "....."])), 1);
    assert_eq!(day03::part_one(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])), 1);
}

#[laravel::test]
fn part_one_counts_two_squares_in_each_small_map() {
    assert_eq!(day03::part_one(&map(&["#..#", ".##.", ".##.", "#..#"])), 2);
    assert_eq!(day03::part_one(&map(&["#...#", ".....", "..#.#", ".....", "#.#.#"])), 2);
    assert_eq!(
        day03::part_one(&map(&[
            "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#"
        ])),
        2
    );
    assert_eq!(day03::part_one(&map(&[".##..", ".##.#", ".....", "#.##.", "..##."])), 2);
}

#[laravel::test]
fn part_one_counts_small_and_large_squares() {
    assert_eq!(day03::part_one(&map(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"])), 5);
}

#[laravel::test]
fn part_one_counts_every_square_in_a_full_map() {
    assert_eq!(
        day03::part_one(&map(&["#####", "#####", "#####", "#####", "#####"])),
        30
    );
}

#[laravel::test]
fn part_two_counts_one_square_at_any_rotation() {
    assert_eq!(day03::part_two(&map(&["#...#", ".....", ".....", ".....", "#...#"])), 1);
    assert_eq!(day03::part_two(&map(&[".#...", "....#", ".....", "#....", "...#."])), 1);
    assert_eq!(day03::part_two(&map(&["..#..", ".....", "#...#", ".....", "..#.."])), 1);
    assert_eq!(
        day03::part_two(&map(&[
            "....#..", ".......", "#......", ".......", "......#", ".......", "..#...."
        ])),
        1
    );
}

#[laravel::test]
fn part_two_counts_six_squares_in_each_mixed_map() {
    assert_eq!(
        day03::part_two(&map(&[
            "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#"
        ])),
        6
    );
    assert_eq!(
        day03::part_two(&map(&[
            "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#.."
        ])),
        6
    );
}

#[laravel::test]
fn part_two_counts_rotated_squares_in_a_dense_map() {
    assert_eq!(day03::part_two(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])), 5);
}

#[laravel::test]
fn part_two_counts_every_square_in_a_full_map() {
    assert_eq!(day03::part_two(&map(&["#######"; 7])), 196);
}
