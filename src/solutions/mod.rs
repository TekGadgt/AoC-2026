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
}
