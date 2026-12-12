use app::solutions::day06;

const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

#[laravel::test]
fn part_one_finds_the_light_in_the_middle_of_the_grid() {
    assert_eq!(day06::part_one(EXAMPLE), 6);
}

#[laravel::test]
fn part_two_places_a_light_once_the_anchors_line_up() {
    let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    assert_eq!(day06::position(EXAMPLE, &anchors, 7), (12, 22));
}
