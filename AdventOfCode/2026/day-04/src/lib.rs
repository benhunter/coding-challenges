use std::str::FromStr;
use util::{parse_grid_chars, ParseError};
use itertools::Itertools;

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let parabolas: Parabolas = input.parse()?;
    todo!()
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    todo!()
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Parabolas {
    barcodes: Vec<Vec<char>>,
}

impl FromStr for Parabolas {
    fn from_str(s: &str) -> Result<Parabolas, ParseError> {
        let lines = parse_grid_chars(s)?;
        Ok(Parabolas {
            barcodes: lines,
        })
    }

    type Err = ParseError;
}

fn min_instructions(barcode: &str) -> Result<i64, String> {
    for i in 1..barcode.len() {
        let slice = &barcode[0..i];
        println!("{i}, {}", slice);
        // does it repeat?

        let mut repeats = true;
        barcode.chars().chunks(i).into_iter().for_each(|c| {
            let chunk: String = c.collect();
            // println!("{chunk}");

            if chunk.len() < slice.len() {
                // check s against partial slice
                if chunk == slice[0..chunk.len()] {
                    // end
                } else {
                    repeats = false;
                }
            } else if chunk != slice {
                // println!("{chunk} != {slice}");
                repeats = false;
            }
        });
        if repeats {
            println!("found {slice}");
            return Ok(i as i64)
        }
    };
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual: usize = input.parse::<Parabolas>()?.barcodes.len();
        let expected = 6;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_min_instructions_a() -> Result<(), String> {
        let input = "rgbrgbrgbr";
        let actual = min_instructions(input)?;
        let solution = 3;
        assert_eq!(actual, solution);
        Ok(())
    }

    // #[test]
    fn test_part1() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part1(input)?;
        let solution = 16;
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
