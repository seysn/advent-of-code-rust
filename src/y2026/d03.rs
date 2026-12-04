use std::fmt::Display;

use crate::collections::{Grid, Point};

#[derive(Debug, PartialEq)]
pub enum Cell {
	Tree,
	Ground,
}

impl From<char> for Cell {
	fn from(value: char) -> Self {
		match value {
			'#' => Self::Tree,
			_ => Self::Ground,
		}
	}
}

impl Display for Cell {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Cell::Tree => write!(f, "#"),
			Cell::Ground => write!(f, "."),
		}
	}
}

pub fn parse_input(input: &str) -> Grid<Cell> {
	Grid::new(input)
}

pub fn part1(input: &Grid<Cell>) -> usize {
	let trees = input.find_all(&Cell::Tree);

	let mut res = 0;
	for top_left in &trees {
		// For every tree with higher x of current tree + same y
		for top_right in trees.iter().filter(|p| p.0 > top_left.0 && p.1 == top_left.1) {
			let diff_x = top_right.0 - top_left.0;

			let bottom_left = Point(top_left.0, top_left.1 + diff_x);
			let bottom_right = Point(top_left.0 + diff_x, top_left.1 + diff_x);
			if input.in_bounds(bottom_left)
				&& input.in_bounds(bottom_right)
				&& *input.get(bottom_left) == Cell::Tree
				&& *input.get(bottom_right) == Cell::Tree
			{
				res += 1;
			}
		}
	}

	res
}

pub fn part2(input: &Grid<Cell>) -> usize {
	let trees = input.find_all(&Cell::Tree);

	let mut res = 0;
	for top_left in &trees {
		// For every tree with higher x of current tree + same or higher y
		for top_right in trees.iter().filter(|p| p.0 > top_left.0 && p.1 >= top_left.1) {
			let diff_x = top_right.0 - top_left.0;
			let diff_y = top_right.1 - top_left.1;

			let bottom_left = Point(top_left.0 - diff_y, top_left.1 + diff_x);
			let bottom_right = Point(bottom_left.0 + diff_x, bottom_left.1 + diff_y);
			if input.in_bounds(bottom_left)
				&& input.in_bounds(bottom_right)
				&& *input.get(bottom_left) == Cell::Tree
				&& *input.get(bottom_right) == Cell::Tree
			{
				res += 1;
			}
		}
	}

	res
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE: &str = ".##..
.##.#
.....
#.##.
..##.";

	const EXAMPLE2: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE)), 2);
	}

	#[test]
	fn example_part2() {
		assert_eq!(part2(&parse_input(EXAMPLE2)), 5);
	}
}
