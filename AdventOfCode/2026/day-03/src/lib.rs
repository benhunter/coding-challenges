use std::{println, str::FromStr};
use util::{parse_grid_chars, ParseError};

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let map: Map = input.parse()?;
    println!("{:?}", input);
    // From the top-left, at every '#', see if there are 3 more '#' forming a square.

    let mut squares: i64 = 0;

    let y_len = map.lines.len();
    println!("y {:?}", y_len);
    println!("x {:?}", map.lines.first().expect("row").len());
    (0..map.lines.len()).for_each(|y| {
        (0..map.lines.get(y).expect("row").len()).for_each(|x| {
            // println!("{} {}", x, y);
            if *map.lines.get(y).expect("row").get(x).expect("col") == '#' {
                println!("# at {x},{y}");
                // search right for #
                // get list of # to the right
                let row = map.lines.get(y).expect("row");
                let right = &row[x + 1..];
                println!("right={:?}", right);

                right.iter().enumerate().for_each(|(i, r)| {
                    if *r == '#' {
                        let dist = i + 1;
                        println!("# at i={i}, dist={dist}, y={y}, y_len={y_len}");

                        // Search down for dist
                        if y + dist < y_len
                            && map.lines[y + dist][x] == '#' {
                                println!("found # down dist={dist}");

                                // Search for bottom-right
                                let br_x = x + dist;
                                let br_y = y + dist;
                                if map.lines[br_y][br_x] == '#' {
                                    println!("found bottom-right br at {}, {}", br_x, br_y);
                                    squares += 1;
                                }
                        }
                    }
                });



                // same length down
                // same length down+right
            }
        });
    });

    Ok(squares)
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    todo!()
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Map {
    lines: Vec<Vec<char>>,
}

impl FromStr for Map {
    fn from_str(s: &str) -> Result<Map, ParseError> {
        let lines = parse_grid_chars(s)?;
        Ok(Map {
            lines,
        })
    }

    type Err = ParseError;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> Result<(), String> {
        let input = "#...#
.....
.....
.....
#...#";
        let actual = input.parse::<Map>()?.lines.len();
        let expected = 5;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<(), String> {
        let input = "#...#
.....
.....
.....
#...#";
        let actual = solve_part1(input)?;
        let solution = 1;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_b() -> Result<(), String> {
        let input = ".#..#
.....
.....
.#..#
.....";
        let actual = solve_part1(input)?;
        let solution = 1;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_c() -> Result<(), String> {
        let input = ".....
.....
.##..
.##..
.....";
        let actual = solve_part1(input)?;
        let solution = 1;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_d() -> Result<(), String> {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let actual = solve_part1(input)?;
        let solution = 1;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_e() -> Result<(), String> {
        let input = "#..#
.##.
.##.
#..#";
        let actual = solve_part1(input)?;
        let solution = 2;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_f() -> Result<(), String> {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        let actual = solve_part1(input)?;
        let solution = 5;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part1_g() -> Result<(), String> {
        let input = "#####
#####
#####
#####
#####";
        let actual = solve_part1(input)?;
        let solution = 30;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_solve_part1() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part1(input)?;
        let solution = 331; // TODO submit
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
