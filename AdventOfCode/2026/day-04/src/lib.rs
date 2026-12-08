use std::str::FromStr;
use util::{parse_grid_chars, ParseError};

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let item: Item = input.parse()?;
    todo!()
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    todo!()
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Item {
    lines: Vec<Vec<char>>,
}

impl FromStr for Item {
    fn from_str(s: &str) -> Result<Item, ParseError> {
        let lines = parse_grid_chars(s)?;
        Ok(Item {
            lines,
        })
    }

    type Err = ParseError;
}

fn shortest(barcode: &str) -> &str {
    let mut instructions = "";

    for x in 0..barcode.len() {
        println!("{x}");
        instructions = &barcode[0..x];
        instructions.repeat();
    }

    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let item: Item = input.parse()?;
        let actual = item.lines.len();
        let expected = 6;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_shortest() -> Result<(), String> {
        let actual = shortest("rgbrgbrgbr");
        let expected = "rgb";
        assert_eq!(actual, expected);
        Ok(())
    }

    // #[test]
    fn test_part1() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part1(input)?;
        let solution = 0;
        assert_eq!(actual, solution);
        Ok(())
    }

    // #[test]
    fn test_solve_part1() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part1(input)?;
        let solution = 0;
        assert_eq!(actual, solution);
        Ok(())
    }

    // #[test]
    fn test_part2() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part2(input)?;
        let solution = 0;
        assert_eq!(actual, solution);
        Ok(())
    }

    // #[test]
    fn test_solve_part2() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part2(input)?;
        let solution = 0;
        assert_eq!(actual, solution);
        Ok(())
    }
}
