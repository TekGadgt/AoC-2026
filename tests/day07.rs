use app::solutions::day07;

const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

#[laravel::test]
fn part_one_follows_the_instructions_to_the_shovel() {
    assert_eq!(day07::part_one(EXAMPLE), "10185,13797");
}

#[laravel::test]
fn part_two_works_backwards_to_locations_nothing_defines() {
    let instructions = "\
A is at 10,20
M is between A and X
M is at 14,26
";

    assert_eq!(day07::part_two(instructions), "18,32");
}

#[laravel::test]
fn part_two_combines_rules_that_cannot_place_x_alone() {
    let instructions = "\
A is at 0,0
B is at 14,14
M is between A and X
N is between M and B
N is +1,+1 from X
";

    assert_eq!(day07::part_two(instructions), "8,8");
}
