use app::solutions::day05;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

#[laravel::test]
fn part_one_sums_every_number_reachable_in_three_presses() {
    assert_eq!(day05::part_one(EXAMPLE), 4268);
}

#[laravel::test]
fn part_two_sums_every_number_that_fits_on_the_screen() {
    assert_eq!(day05::part_two(EXAMPLE), 35332647);
}
