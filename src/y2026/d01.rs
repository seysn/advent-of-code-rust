use std::{cmp::Ordering, collections::HashMap};

pub fn parse_input(input: &str) -> Vec<i32> {
	input.lines().map(|line| line.parse().unwrap()).collect()
}

fn solve(input: &[i32], sort_fn: impl Fn(&usize, &usize) -> Ordering) -> i32 {
	let mut counter: HashMap<i32, usize> = HashMap::new();
	for i in input {
		*counter.entry(*i).or_default() += 1;
	}

	let mut counter: Vec<(i32, usize)> = counter.iter().map(|(k, v)| (*k, *v)).collect();
	counter.sort_by(|(_, a), (_, b)| sort_fn(a, b));

	let (fst, _) = counter[0];
	let (snd, _) = counter[1];
	let (trd, _) = counter[2];

	fst * snd * trd
}

pub fn part1(input: &[i32]) -> i32 {
	solve(input, |a, b| a.cmp(b).reverse())
}

pub fn part2(input: &[i32]) -> i32 {
	solve(input, |a, b| a.cmp(b))
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE)), 186276);
	}

	#[test]
	fn example_part2() {
		assert_eq!(part2(&parse_input(EXAMPLE)), 193050);
	}
}
