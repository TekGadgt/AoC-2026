pub type Part = fn(&str) -> String;

macro_rules! days {
    ($($day:literal => $module:ident [$($part:ident),* $(,)?]),* $(,)?) => {
        $(pub mod $module;)*

        pub fn find(day: u8) -> Option<Vec<Part>> {
            match day {
                $($day => Some(vec![$((|input| $module::$part(input).to_string()) as Part),*]),)*
                _ => None,
            }
        }
    };
}

days! {
    1 => day01 [part_one, part_two],
    2 => day02 [part_one, part_two],
    3 => day03 [part_one, part_two],
    4 => day04 [part_one, part_two],
    5 => day05 [part_one, part_two],
    6 => day06 [part_one, part_two],
    7 => day07 [part_one, part_two],
    8 => day08 [part_one, part_two],
    9 => day09 [part_one, part_two],
    10 => day10 [part_one, part_two],
    11 => day11 [part_one, part_two],
    12 => day12 [part_one],
}
