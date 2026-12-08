use std::collections::HashMap;

use crate::collections::{Point, Vector};

#[derive(Debug)]
pub enum Instruction {
	Point(Point),
	Vector(Vector, String),
	Between(String, String),
}

pub fn parse_input(input: &str) -> HashMap<String, Instruction> {
	input
		.lines()
		.map(|line| {
			if let Some((name, point)) = line.split_once(" is at ") {
				let (x, y) = point.split_once(',').unwrap();
				(name.to_owned(), Instruction::Point(Point(x.parse().unwrap(), y.parse().unwrap())))
			} else if let Some((name, locations)) = line.split_once(" is between ") {
				let (a, b) = locations.split_once(" and ").unwrap();
				(name.to_owned(), Instruction::Between(a.to_string(), b.to_string()))
			} else if let Some((name, location)) = line.split_once(" is ") {
				let (v, location) = location.split_once(" from ").unwrap();
				let (x, y) = v.split_once(',').unwrap();
				(
					name.to_owned(),
					Instruction::Vector(Vector(x.parse().unwrap(), y.parse().unwrap()), location.to_owned()),
				)
			} else {
				unreachable!()
			}
		})
		.collect()
}

fn solve(name: &str, input: &HashMap<String, Instruction>) -> Point {
	match input.get(name).unwrap() {
		Instruction::Point(point) => *point,
		Instruction::Vector(vector, a) => {
			let a = solve(a, input);
			a + vector
		}
		Instruction::Between(a, b) => {
			let a = solve(a, input);
			let b = solve(b, input);
			Point((a.0 + b.0) / 2, (a.1 + b.1) / 2)
		}
	}
}

pub fn part1(input: &HashMap<String, Instruction>) -> String {
	let res = solve("SHOVEL", input);
	format!("{},{}", res.0, res.1)
}

#[allow(unused_variables)]
pub fn part2(input: &HashMap<String, Instruction>) -> usize {
	// TODO
	0
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE)), "10185,13797");
	}
}
