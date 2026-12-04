use std::cmp::Reverse;
use std::collections::HashMap;

pub fn solve_part1(input: &str) -> Result<i64, String> {
    solve(input, true)
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    solve(input, false)
}

pub fn solve(input: &str, largest: bool) -> Result<i64, String> {
    let list: Vec<i64> = parse(input)?;
    let mut counts: HashMap<i64, i64> = HashMap::new();

    list.iter().for_each(|i| {
        if counts.contains_key(i) {
            let count = counts.get(i).expect("Counts must be i64");
            counts.insert(*i, *count + 1);
        } else {
            counts.insert(*i, 1);
        }
    });

    let mut counts: Vec<_> = counts.iter().collect();
    if largest {
        counts.sort_by_key(|(_, value)| Reverse(*value));
    } else {
        counts.sort_by_key(|(_, value)| *value);
    }

    Ok(counts[0].0 * counts[1].0 * counts[2].0)
}

fn parse(input: &str) -> Result<Vec<i64>, String> {
    Ok(input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = parse(input)?.len();
        let expected = 21;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part1(input)?;
        let solution = 186276;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_solve_part1() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part1(input)?;
        let solution = 59343240;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part2(input)?;
        let solution = 193050;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_solve_part2() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part2(input)?;
        let solution = 305154080;
        assert_eq!(actual, solution);
        Ok(())
    }
}
