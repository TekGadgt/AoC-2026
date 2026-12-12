use app::solutions::day08;

const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

#[laravel::test]
fn part_one_extends_the_seed_the_same_way_as_the_example() {
    let after_step_eleven = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
    let extended: String = (0..after_step_eleven.len() as u128)
        .map(|position| day08::letter_at("abcde", position))
        .collect();

    assert_eq!(extended, after_step_eleven);
}

#[laravel::test]
fn part_one_reads_the_password_from_the_extended_string() {
    assert_eq!(day08::part_one(EXAMPLE), "dceacbed");
}

#[laravel::test]
fn part_two_reads_the_password_after_the_protocol_change() {
    assert_eq!(day08::part_two(EXAMPLE), "edebcaac");
}
