use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug)]
pub struct Barcode(String);

pub fn parse_input(input: &str) -> Vec<Barcode> {
	input.lines().map(|line| Barcode(line.to_owned())).collect()
}

impl Barcode {
	fn shortest_sequence(&self) -> usize {
		let unique: HashSet<char> = self.0.chars().filter(|ch| ch.is_ascii_alphabetic()).collect();
		if unique.len() <= 1 {
			return 1;
		}

		// 10000 should be enough
		'outer: for n in unique.len()..10000 {
			let chunks: Vec<&[u8]> = self.0.as_bytes().chunks(n).collect();
			for i in 0..n {
				if !chunks
					.iter()
					.map(|chunk| chunk.get(i))
					.filter(|color| !matches!(color, Some(b'?') | None))
					.all_equal()
				{
					continue 'outer;
				}
			}

			return n;
		}

		unreachable!()
	}

	fn merge(mut self, rhs: &Self) -> Self {
		self.0.push_str(&rhs.0);
		self
	}
}

pub fn part1(input: &[Barcode]) -> usize {
	input.iter().map(|barcode| barcode.shortest_sequence()).sum()
}

pub fn part2(input: &[Barcode]) -> usize {
	input.iter().fold(Barcode(String::new()), |a, b| a.merge(b)).shortest_sequence()
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

	const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE_1)), 16);
	}

	#[test]
	fn example_part2() {
		assert_eq!(part2(&parse_input(EXAMPLE_2)), 16);
	}
}
