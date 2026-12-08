use std::str::FromStr;
use util::{parse_grid_chars, Coord, ParseError, Vector};

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let map: Map = input.parse()?;
    // From the top-left, at every '#', see if there are 3 more '#' forming a square.

    let mut squares: i64 = 0;

    let y_len = map.lines.len();
    (0..map.lines.len()).for_each(|y| {
        (0..map.lines.get(y).expect("row").len()).for_each(|x| {
            if *map.lines.get(y).expect("row").get(x).expect("col") == '#' {
                // search right for #
                // get list of # to the right
                let row = map.lines.get(y).expect("row");
                let right = &row[x + 1..];

                right.iter().enumerate().for_each(|(i, r)| {
                    if *r == '#' {
                        let dist = i + 1;

                        // Search down for dist
                        if y + dist < y_len && map.lines[y + dist][x] == '#' {
                            // Search for bottom-right
                            let br_x = x + dist;
                            let br_y = y + dist;
                            if map.lines[br_y][br_x] == '#' {
                                squares += 1;
                            }
                        }
                    }
                });
            }
        });
    });

    Ok(squares)
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    let mut squares: i64 = solve_part1(input)?;

    let map: Map = input.parse()?;
    let y_len = map.lines.len();
    let x_len = map.lines[0].len();

    (0..map.lines.len()).for_each(|y| {
        (0..map.lines[y].len()).for_each(|x| {
            if map.lines[y][x] == '#' {
                // Search right and down for #. Exclude the y row and x column. Look only for rotations from right to down.
                for cand_y in y + 1..y_len {
                    for cand_x in x + 1..x_len {
                        if map.lines[cand_y][cand_x] == '#' {
                            let cand = Coord::new(cand_x as i64, cand_y as i64);
                            let trans = Vector::new((cand_x - x) as i64, (cand_y - y) as i64);

                            // Test candidate.
                            let bottom_right_trans = trans.rotate_cw_90();
                            let mut bottom_right = cand.translate(bottom_right_trans);

                            if bottom_right.x < 0 {
                                bottom_right.x = x_len as i64 - bottom_right.x;
                            }
                            if bottom_right.y < 0 {
                                bottom_right.y = y_len as i64 - bottom_right.y;
                            }
                            if bottom_right.x < x_len as i64
                                && bottom_right.y < y_len as i64
                                && map.lines[bottom_right.y as usize][bottom_right.x as usize]
                                    == '#'
                            {
                                let bottom_left_trans = bottom_right_trans.rotate_cw_90();
                                let mut bottom_left = bottom_right.translate(bottom_left_trans);
                                if bottom_left.x < 0 {
                                    bottom_left.x = x_len as i64 - bottom_left.x;
                                }
                                if bottom_left.y < 0 {
                                    bottom_left.y = y_len as i64 - bottom_left.y;
                                }
                                if bottom_left.x < x_len as i64
                                    && bottom_left.y < y_len as i64
                                    && map.lines[bottom_left.y as usize][bottom_left.x as usize]
                                        == '#'
                                {
                                    squares += 1;
                                }
                            }
                        }
                    }
                }
            }
        });
    });

    Ok(squares)
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Map {
    lines: Vec<Vec<char>>,
}

impl FromStr for Map {
    fn from_str(s: &str) -> Result<Map, ParseError> {
        let lines = parse_grid_chars(s)?;
        Ok(Map { lines })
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

    #[test]
    fn test_part2_a() -> Result<(), String> {
        let input = ".#...
....#
.....
#....
...#.";
        let actual = solve_part2(input)?;
        let solution = 1;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part2_b() -> Result<(), String> {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let actual = solve_part2(input)?;
        let solution = 6;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part2_c() -> Result<(), String> {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let actual = solve_part2(input)?;
        let solution = 196;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_solve_part2() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part2(input)?;
        let solution = 1369;
        assert_eq!(actual, solution);
        Ok(())
    }
}
