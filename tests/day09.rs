use app::solutions::day09;

const FIRST: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
const SMALL: &str = "F-7\n|#|\nL-J\n";
const LARGER: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

#[laravel::test]
fn part_one_deduces_the_first_example() {
    assert_eq!(day09::repair(FIRST), "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
    assert_eq!(day09::part_one(FIRST), 290521);
}

#[laravel::test]
fn part_one_times_a_fully_drawn_board() {
    assert_eq!(day09::part_one(SMALL), 50104);
}

#[laravel::test]
fn part_one_deduces_the_larger_example() {
    let repaired = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    assert_eq!(day09::repair(LARGER), repaired);
    assert_eq!(day09::part_one(LARGER), 1853455);
}

#[laravel::test]
fn part_two_closes_the_first_example_into_one_loop() {
    assert_eq!(day09::complete(FIRST), "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ");
    assert_eq!(day09::part_two(FIRST), 662985);
}

#[laravel::test]
fn part_two_closes_the_larger_example_into_one_loop() {
    let repaired = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    assert_eq!(day09::complete(LARGER), repaired);
    assert_eq!(day09::part_two(LARGER), 2663193);
}
