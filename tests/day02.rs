use app::solutions::day02;

#[laravel::test]
fn part_one_sums_the_distance_to_each_next_waypoint() {
    assert_eq!(day02::part_one("obbvb"), 16);
    assert_eq!(day02::part_one("roygbv"), 11);
    assert_eq!(day02::part_one("vbgyor"), 30);
    assert_eq!(day02::part_one("vvvvvv"), 35);
}

#[laravel::test]
fn part_two_rearranges_the_program_to_travel_the_furthest() {
    assert_eq!(day02::part_two("rybryb"), 32);
    assert_eq!(day02::part_two("vrvbvg"), 33);
    assert_eq!(day02::part_two("groovyyoyo"), 55);
    assert_eq!(day02::part_two("roygbvroygbvroygbv"), 103);
}
