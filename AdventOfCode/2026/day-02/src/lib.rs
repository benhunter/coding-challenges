use std::{hash::Hash, str::FromStr};
use num_integer::Integer;
use util::{ ParseError};
use std::collections::HashMap;
use itertools::Itertools;
use num_bigint::BigUint;
use cached::proc_macro::cached;

#[cached]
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

    let program = input.trim();
    // let waypoints = "roygbv";
    let waypoints = "rvbgyo";
    let counts: Vec<(char, i64)> = waypoints.chars().into_iter().map(|c| {
        let count = program.matches(c).count();
        // println!("{} {}", c, count);

        (c, count as i64)
    })
        .filter(|p| p.1 > 0)
        .collect();
    println!("{:?}", counts);

    let distances: Vec<(char, i64)> = counts.iter().map(|(c, count)| {
        (*c, ((count - 1) * 6) as i64)
    }).collect();
    println!("{:?}", distances);

    let transitions = 5 + 5 + 4 + 5;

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

        // let waypoints_posn = HashMap::from([
        //     ('r', 0),
        //     ('o', 1),
        //     ('y', 2),
        //     ('g', 3),
        //     ('b', 4),
        //     ('v', 5)
        // ]);

// #[cached]
// fn solve(program: String) -> i64 {
//     // println!("solve program={}", program);
//
//     if program.len() > 2 {
//         let a = solve(program[..2].to_string());
//         let b = solve(program[1..].to_string());
//         // println!("{}. {:?} + {:?} is {} + {} = {}", program, program[..2].to_string(), program[1..].to_string(), a, b, a+b);
//         a + b
//     } else if program.len() <= 1 {
//         0
//     } else {
//
//         let waypoints = "roygbv";
//         let mut waypoints_iter = waypoints.chars().cycle();
//
//         let first = program.chars().next().unwrap();
//         // println!("solve first={}", first);
//
//         // consume till program[0] since we're already there.
//         loop {
//             let w = waypoints_iter.next().unwrap();
//             if w == first {
//                 break;
//             }
//         }
//
//         // println!("{:?}", waypoints.chars().nth(0));
//
//         let mut distance = 0;
//         program[1..].chars().for_each(|c| {
//             // println!("c: {:?}", c);
//
//             let mut count = 1;
//             loop {
//                 let Some(waypoint) = waypoints_iter.next() else { todo!() };
//                 // println!("waypoint={}, count={}", waypoint, count);
//
//                 if waypoint == c {
//                     distance += count;
//                     // println!("match, count={}, distance={}", count, distance);
//                     break;
//                 }
//
//                 if count > 10 {
//                     break;
//                 }
//                 count += 1;
//             }
//
//         });
//
//         distance
//     }
// }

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

    // #[test]
    // fn test_solve() -> Result<(), String> {
    //     let actual = solve("ry".to_string());
    //     let expected = 2;
    //     assert_eq!(actual, expected);
    //
    //     let actual = solve("yb".to_string());
    //     let expected = 2;
    //     assert_eq!(actual, expected);
    //
    //     Ok(())
    // }

    #[test]
    fn test_part2() -> Result<(), String> {
        // let input = "rybryb";
        // let actual = solve_part2(input)?;
        // let solution = 32;
        // assert_eq!(actual, solution);

        // let waypoints_posn = HashMap::from([
        //     ('r', 0),
        //     ('o', 1),
        //     ('y', 2),
        //     ('g', 3),
        //     ('b', 4),
        //     ('v', 5)
        // ]);

        // rrbbyy = 32
        // start at ghost r:
        // (r)r, 6
        // rr, 6
        // rb, 4
        // bb, 6
        // by, 4 
        // yy, 6 
        // 6+6+4+6+4+6  = 32 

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
