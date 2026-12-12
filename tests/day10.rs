use app::solutions::day10;

const FIRST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

const SECOND: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

const THIRD: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

#[laravel::test]
fn part_one_finds_the_fewest_instructions_for_each_region() {
    assert_eq!(day10::fewest_instructions(FIRST), 28);
    assert_eq!(day10::fewest_instructions(SECOND), 36);
    assert_eq!(day10::fewest_instructions(THIRD), 48);
}

#[laravel::test]
fn part_one_multiplies_the_regions_together() {
    let input = format!("{FIRST}\n\n{SECOND}\n\n{THIRD}\n");

    assert_eq!(day10::part_one(&input), 48384);
}

#[laravel::test]
fn part_two_finds_the_fewest_broadcasts_for_each_region() {
    assert_eq!(day10::fewest_broadcasts(FIRST), 21);
    assert_eq!(day10::fewest_broadcasts(SECOND), 16);
    assert_eq!(day10::fewest_broadcasts(THIRD), 34);
}

#[laravel::test]
fn part_two_multiplies_the_regions_together() {
    let input = format!("{FIRST}\n\n{SECOND}\n\n{THIRD}\n");

    assert_eq!(day10::part_two(&input), 21 * 16 * 34);
}
