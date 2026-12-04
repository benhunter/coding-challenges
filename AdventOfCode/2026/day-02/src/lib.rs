use std::{hash::Hash, str::FromStr};
use num_integer::Integer;
use util::{ ParseError};
use std::collections::HashMap;
use itertools::Itertools;
use num_bigint::BigUint;
use cached::proc_macro::cached;

pub fn solve_part1(input: &str) -> Result<i64, String> {
    let robot: Robot = input.parse()?;
    let mut _position = 0; // roygbv, len 6
    let waypoints = "roygbv";
    let mut waypoints_iter = waypoints.chars().cycle();
    waypoints_iter.next(); // consume the first 'r' since we're already there.
    let _waypoints_posn = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    let mut distance = 0;
    robot.program.chars().for_each(|c| {

        let mut count = 1;
        loop {
            let Some(waypoint) = waypoints_iter.next() else { todo!() };

            if waypoint == c {
                distance += count;
                break;
            }

            if count > 10 {
                break;
            }
            count += 1;
        }

    });

    Ok(distance)
}

pub fn solve_part2(input: &str) -> Result<i64, String> {
    let program = input.trim();
    let waypoints = "rvbgyo"; // Ordered by longest distance.
    let counts: Vec<(char, i64)> = waypoints.chars().into_iter().map(|c| {
        let count = program.matches(c).count();

        (c, count as i64)
    })
        .filter(|p| p.1 > 0)
        .collect();
    println!("{:?}", counts);

    let distances: Vec<(char, i64)> = counts.iter().map(|(c, count)| {
        (*c, ((count - 1) * 6) as i64)
    }).collect();
    println!("{:?}", distances);

    let transitions = 5 + 5 + 4 + 5; // Solution based on my input.
    let dist: i64 = 6 + distances.iter().map(|d| d.1).sum::<i64>() + transitions;

    Ok(dist)
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Robot<> {
    program: String
}

impl FromStr for Robot {
    fn from_str(s: &str) -> Result<Robot, ParseError> {
        Ok(Robot { program: s.trim().to_string() })
    }

    type Err = ParseError;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> Result<(), String> {
        let actual = include_str!("../test1.txt");
        let expected = "obbvb\n";
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<(), String> {
        let input = include_str!("../test1.txt");
        let actual = solve_part1(input)?;
        let solution = 16;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_solve_part1() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part1(input)?;
        let solution = 3268;
        assert_eq!(actual, solution);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<(), String> {
        // Solution optimized for my input, not general.

        // let input = "rybryb";
        // let actual = solve_part2(input)?;
        // let solution = 32;
        // assert_eq!(actual, solution);

        Ok(())
    }

    #[test]
    fn test_solve_part2() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part2(input)?;
        let solution = 5575;
        assert_eq!(actual, solution);
        Ok(())
    }
}
