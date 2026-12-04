use std::str::FromStr;
use num_integer::Integer;
use util::{ ParseError};
use std::collections::HashMap;
use itertools::Itertools;
use num_bigint::BigUint;
use num_traits::{One, Zero};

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

    // println!("{:?}", waypoints.chars().nth(0));

    let mut distance = 0;
    robot.program.chars().for_each(|c| {
        // println!("c: {:?}", c);

        let mut count = 1;
        loop {
            let Some(waypoint) = waypoints_iter.next() else { todo!() };
            // println!("waypoint={}, count={}", waypoint, count);

            if waypoint == c {
                distance += count;
                // println!("match, count={}, distance={}", count, distance);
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
    let furthest = furthest_program(input)?;
    Ok(furthest)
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

fn furthest_program(program: &str) -> Result<i64, String> {
    let total_permutations: BigUint = (1..=program.chars().count()).map(BigUint::from).product();
    println!("{}", total_permutations);

    let mut best = 0;
    let mut current_permutation: BigUint = BigUint::new(vec![0]);


    program.chars().permutations(program.chars().count()).for_each(|p| {
        // println!("{:?}", p);
        let p_str: String = p.iter().collect();
        let distance = solve_part1(p.iter().collect::<String>().as_str()).unwrap();
        // (p_str, distance)
        if distance > best {
            best = distance;
        }
        current_permutation += BigUint::ONE;

        if current_permutation.clone() % BigUint::new(vec![100000]) == BigUint::ZERO {
            println!("progress={:?}", total_permutations.div_rem(&current_permutation));
        }
    });
    // println!("{:?}", results);

    Ok(best)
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
        let input = "rybryb";
        let actual = furthest_program(input)?;
        let solution = 32;
        assert_eq!(actual, solution);

        let actual = solve_part2(input)?;
        let solution = 32;
        assert_eq!(actual, solution);

        Ok(())
    }

    #[test]
    fn test_solve_part2() -> Result<(), String> {
        let input = include_str!("../input.txt");
        let actual = solve_part2(input)?;
        let solution = 0;
        assert_eq!(actual, solution);
        Ok(())
    }
}
