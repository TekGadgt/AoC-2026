pub fn part_one(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|barcode| !barcode.is_empty())
        .map(shortest_program)
        .sum()
}

pub fn part_two(input: &str) -> usize {
    let barcode: String = input.split_whitespace().collect();

    shortest_program(&barcode)
}

fn shortest_program(barcode: &str) -> usize {
    let colors: Vec<char> = barcode.chars().collect();

    (1..colors.len())
        .find(|&length| repeats_every(&colors, length))
        .unwrap_or(colors.len())
}

fn repeats_every(colors: &[char], length: usize) -> bool {
    let mut program = vec![None; length];

    colors.iter().enumerate().filter(|&(_, &color)| color != '?').all(|(position, &color)| {
        let instruction = &mut program[position % length];

        *instruction.get_or_insert(color) == color
    })
}
