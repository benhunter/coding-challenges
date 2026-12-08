use std::{println, str::FromStr};
use util::{Coord, ParseError, Vector, parse_grid_chars};

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let map: Map = input.parse()?;
    // println!("{:?}", input);
    // From the top-left, at every '#', see if there are 3 more '#' forming a square.

    let mut squares: i64 = 0;

    let y_len = map.lines.len();
    // println!("y {:?}", y_len);
    // println!("x {:?}", map.lines.first().expect("row").len());
    (0..map.lines.len()).for_each(|y| {
        (0..map.lines.get(y).expect("row").len()).for_each(|x| {
            // println!("{} {}", x, y);
            if *map.lines.get(y).expect("row").get(x).expect("col") == '#' {
                // println!("# at {x},{y}");
                // search right for #
                // get list of # to the right
                let row = map.lines.get(y).expect("row");
                let right = &row[x + 1..];
                // println!("right={:?}", right);

                right.iter().enumerate().for_each(|(i, r)| {
                    if *r == '#' {
                        let dist = i + 1;
                        // println!("# at i={i}, dist={dist}, y={y}, y_len={y_len}");

                        // Search down for dist
                        if y + dist < y_len
                            && map.lines[y + dist][x] == '#' {
                                // println!("found # down dist={dist}");

                                // Search for bottom-right
                                let br_x = x + dist;
                                let br_y = y + dist;
                                if map.lines[br_y][br_x] == '#' {
                                    // println!("found bottom-right br at {}, {}", br_x, br_y);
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
    let map: Map = input.parse()?;
    // println!("{:?}", input);
    // From the top-left, at every '#', see if there are 3 more '#' forming a square.

    let mut squares: i64 = solve_part1(input)?;

    let y_len = map.lines.len();
    let x_len = map.lines[0].len();
    let map_dim = Coord::new(x_len as i64, y_len as i64);
    // println!("y {:?}", y_len);
    // println!("x {:?}", map.lines.first().expect("row").len());

    (0..map.lines.len()).for_each(|y| {
        (0..map.lines[y].len()).for_each(|x| {
            // println!("{} {}", x, y);
            if map.lines[y][x] == '#' {
                // println!("# at {x},{y}");

                // Search right and down for #. Exclude the y row and x column. Look only for rotations from right to down.
                // Get a list of candidate #.

                for cand_y in y + 1..y_len {
                    for cand_x in x + 1..x_len {
                        if map.lines[cand_y][cand_x] == '#' {
                            let trans = Vector::new((cand_x - x) as i64, (cand_y - y) as i64);
                            // println!("candidate {cand_x}, {cand_y}. Translation={trans}");

                            let cand = Coord::new(cand_x as i64, cand_y as i64);

                            // Test candidate.
                            let bottom_right_trans = trans.rotate_cw_90();
                            let mut bottom_right = cand.translate(bottom_right_trans);
                            // if bottom_right < map_dim && map.lines[bottom_right.y as usize][bottom_right.x as usize] == '#' {
                            if bottom_right.x < 0 {
                                bottom_right.x = x_len as i64 - bottom_right.x;
                            }
                            if bottom_right.y < 0 {
                                bottom_right.y = y_len as i64 - bottom_right.y;
                            }
                            if bottom_right.x < x_len as i64 && bottom_right.y < y_len as i64 && map.lines[bottom_right.y as usize][bottom_right.x as usize] == '#' {
                                // println!("found bottom_right {bottom_right}");

                                let bottom_left_trans = bottom_right_trans.rotate_cw_90();
                                let mut bottom_left = bottom_right.translate(bottom_left_trans);
                                if bottom_left.x < 0 {
                                    bottom_left.x = x_len as i64 - bottom_left.x;
                                }
                                if bottom_left.y < 0 {
                                    bottom_left.y = y_len as i64 - bottom_left.y;
                                }
                                // println!("bottom_left {bottom_left}, bottom_left_trans {bottom_left_trans}. bottom_left.x {}, bottom_left.y {}", bottom_left.x as usize, bottom_left.y as usize);
                                if bottom_left.x < x_len as i64 && bottom_left.y < y_len as i64 && map.lines[bottom_left.y as usize][bottom_left.x as usize] == '#' {
                                    // println!("found bottom_left {bottom_left}");
                                    // println!("found square at {x}, {y}");
                                    squares += 1;
                                }
                            }

                        }
                    }
                }

                let row = map.lines.get(y).expect("row");
                let right = &row[x + 1..];
                // println!("right={:?}", right);

                // same rotation down
                // same rotation down+right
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
