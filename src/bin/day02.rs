use advent_of_code_2026::*;
const INPUT: &str = load_input!("day02");

const PATTERN: &str = "roygbv";

fn part1(input: &str) -> usize {
    let cycle = PATTERN.len();
    let mut current = 0;
    let mut distance = 0;

    for ch in input.trim().chars() {
        let next = PATTERN
            .find(ch)
            .unwrap_or_else(|| panic!("route contains an invalid color: {ch:?}"));
        distance += (next + cycle - 1 - current) % cycle + 1;
        current = next;
    }

    distance
}

fn part2(input: &str) -> usize {
    let cycle = PATTERN.len();
    let mut count = 0;
    let mut lowest_non_red = cycle;

    for ch in input.chars().filter(|&ch| ch != '\n' && ch != '\r') {
        let index = PATTERN
            .find(ch)
            .unwrap_or_else(|| panic!("route contains an invalid color: {ch:?}"));

        count += 1;
        if index > 0 {
            lowest_non_red = lowest_non_red.min(index);
        }
    }

    if lowest_non_red == cycle {
        return count * cycle; // Empty route or all reds.
    }

    (count - 1) * cycle + lowest_non_red
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
