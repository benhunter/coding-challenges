use std::str::FromStr;
use util::ParseError;
use itertools::Itertools;

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let parabolas: Parabolas = input.parse()?;
    let sum: i64 = parabolas.barcodes.iter().map(|barcode| min_instructions(barcode).unwrap_or_default()).sum();
    Ok(sum)
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    todo!()
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Parabolas {
    barcodes: Vec<String>,
}

impl FromStr for Parabolas {
    fn from_str(s: &str) -> Result<Parabolas, ParseError> {
        let lines: Vec<String> = s.split_whitespace().map(|line| line.to_string()).collect();
        Ok(Parabolas {
            barcodes: lines,
        })
    }

    type Err = ParseError;
}

fn min_instructions(barcode: &str) -> Result<i64, String> {
    for i in 1..barcode.len() {
        let slice = &barcode[0..i];
        println!("barcode={barcode}, slice={slice}. Testing instruction length i={i}.");

        let mut candidates: Vec<String> = vec![];

        for (slice_i, slice_color) in slice.chars().enumerate() {
            println!("slice_i={slice_i}, color={slice_color}, candy={:?}", &slice[0..slice_i]);
            if slice_color == '?' {
                println!("time to paint");
                for color in "roygbv".chars() {
                    let next_candidate = format!("{}{}{}", &slice[0..slice_i], color, &slice[slice_i+1..slice.len()]);
                    candidates.push(next_candidate);
                }
            } else {
                candidates.push(slice.to_string());
            }
        }
        println!("candidates={:?}", candidates);

        for candidate in candidates {

            // does it repeat?
            let mut repeats = true;
            for c in &barcode.chars().chunks(i) {
                let barcode_chunk: String = c.collect();
                if barcode_chunk.len() < i {
                    if candidate == barcode_chunk {
                        continue;
                    } else {
                        println!("candidate={candidate} != barcode_chunk={barcode_chunk}");
                        repeats = false;
                        break;
                    }
                } else if barcode_chunk != slice {
                    println!("slice={slice} != barcode_chunk={barcode_chunk}");
                    repeats = false;
                    break;
                }
            };

            if repeats {
                println!("found {slice}");
                return Ok(i as i64)
            }
        }
    };
    Err("No solution".to_string())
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

    #[test]
    fn test_min_instructions_b() -> Result<(), String> {
        let input = "?rv";
        let actual = min_instructions(input)?;
        let solution = 2;
        assert_eq!(actual, solution);
        Ok(())
    }

    // #[test]
    fn test_part1() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part1(input)?;
        let solution = 16;
        assert_eq!(actual, solution);
        todo!();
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
