use app::solutions::day12;

const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

#[laravel::test]
fn part_one_crosses_the_workshop_without_recursive_expansion() {
    assert_eq!(day12::fewest_steps(EXAMPLE, 0), 40);
}

#[laravel::test]
fn part_one_crosses_the_workshop_after_eight_recursive_expansions() {
    assert_eq!(day12::fewest_steps(EXAMPLE, 8), 19472200);
}
