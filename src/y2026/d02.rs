use std::collections::HashMap;

pub fn parse_input(input: &str) -> String {
	String::from(input)
}

pub fn part1(input: &str) -> usize {
	const PATTERN: &str = "roygbv";
	let input = input.as_bytes();

	let mut index = 0;
	for (cpt, color) in PATTERN.as_bytes().iter().cycle().enumerate().skip(1) {
		let Some(next) = input.get(index) else {
			return cpt - 1;
		};

		if color == next {
			index += 1;
		}
	}

	unreachable!()
}

pub fn part2(input: &str) -> usize {
	let mut counter: HashMap<u8, usize> = HashMap::new();
	for color in input.as_bytes() {
		*counter.entry(*color).or_default() += 1;
	}

	let mut res = 0;
	let mut prev = b'r';
	let order = b"rvbgyo";
	for color in order {
		if let Some(count) = counter.get(color) {
			for _ in 0..*count {
				match (prev, *color) {
					(a, b) if a == b => {
						res += 6;
					}
					(b'r', b'o') | (b'o', b'y') | (b'y', b'g') | (b'g', b'b') | (b'b', b'v') | (b'v', b'r') => {
						res += 1;
					}
					(b'r', b'y') | (b'o', b'g') | (b'y', b'b') | (b'g', b'v') | (b'b', b'r') | (b'v', b'o') => {
						res += 2;
					}
					(b'r', b'g') | (b'o', b'b') | (b'y', b'v') | (b'g', b'r') | (b'b', b'o') | (b'v', b'y') => {
						res += 3;
					}
					(b'r', b'b') | (b'o', b'v') | (b'y', b'r') | (b'g', b'o') | (b'b', b'y') | (b'v', b'g') => {
						res += 4;
					}
					(b'r', b'v') | (b'o', b'r') | (b'y', b'o') | (b'g', b'y') | (b'b', b'g') | (b'v', b'b') => {
						res += 5;
					}
					_ => unreachable!(),
				}

				prev = *color;
			}
		}
	}

	res
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input("roygbv")), 11);
		assert_eq!(part1(&parse_input("vbgyor")), 30);
		assert_eq!(part1(&parse_input("vvvvvv")), 35);
	}

	#[test]
	fn example_part2() {
		assert_eq!(part2(&parse_input("rybryb")), 32);
		assert_eq!(part2(&parse_input("vrvbvg")), 33);
		assert_eq!(part2(&parse_input("groovyyoyo")), 55);
		assert_eq!(part2(&parse_input("roygbvroygbvroygbv")), 103);
	}
}
