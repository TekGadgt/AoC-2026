use app::solutions::day01;

const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

#[laravel::test]
fn part_one_multiplies_the_three_most_common_ids() {
    assert_eq!(day01::part_one(EXAMPLE), 186276);
}

#[laravel::test]
fn part_two_multiplies_the_three_least_common_ids() {
    assert_eq!(day01::part_two(EXAMPLE), 193050);
}
