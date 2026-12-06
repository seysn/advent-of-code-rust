use std::collections::{hash_map::Entry, HashMap, HashSet, VecDeque};

use crate::collections::Point;

pub fn parse_input(input: &str) -> HashMap<u32, HashSet<u32>> {
	input
		.lines()
		.map(|line| {
			let (left, right) = line.split_once('-').unwrap();

			(left.parse().unwrap(), right.split(',').map(|id| id.parse().unwrap()).collect())
		})
		.collect()
}

pub fn part1(input: &HashMap<u32, HashSet<u32>>) -> u32 {
	let mut connections = input.clone();
	for (k, v) in input {
		for id in v {
			connections.entry(*id).or_default().insert(*k);
		}
	}

	let mut queue = VecDeque::new();
	let mut seen = HashSet::new();
	// Start with ids with only 2 connections because it means they are in the corner of the grid
	for (id, _) in connections.iter().filter(|(_, v)| v.len() == 2) {
		queue.push_back(id);
		seen.insert(id);
	}

	let mut last = &0;
	while let Some(id) = queue.pop_front() {
		if let Some(id_connections) = connections.get(id) {
			for id_connection in id_connections {
				if seen.insert(id_connection) {
					queue.push_back(id_connection);
				}
			}
		}
		last = id;
	}

	*last
}

/// Classic Breadth First Search pathfinding algorithm
fn path(start: u32, goal: u32, connections: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
	let mut frontier = VecDeque::new();
	frontier.push_back(start);
	let mut came_from: HashMap<u32, u32> = HashMap::new();
	'outer: while let Some(current) = frontier.pop_front() {
		let Some(neighbors) = connections.get(&current) else { continue };
		for next in neighbors {
			if let Entry::Vacant(entry) = came_from.entry(*next) {
				frontier.push_back(*next);
				entry.insert(current);
			}

			if *next == goal {
				break 'outer;
			}
		}
	}

	let mut res = Vec::new();
	let mut current = goal;
	while current != start {
		res.push(current);
		current = *came_from.get(&current).unwrap();
	}
	res
}

fn solutions(paths: &[(Point, usize)]) -> Vec<Point> {
	let mut res = Vec::new();
	// 0..100 seems to be enough
	for x in 0..100 {
		for y in 0..100 {
			if paths.iter().all(|(p, d)| (x - p.0).abs() + (y - p.1).abs() == *d as i32) {
				res.push(Point(x, y));
			}
		}
	}
	res
}

fn solve2(input: &HashMap<u32, HashSet<u32>>, p1: Point, p2: Point, p3: Point, goal: u32) -> String {
	let mut connections = input.clone();
	for (k, v) in input {
		for id in v {
			connections.entry(*id).or_default().insert(*k);
		}
	}

	let mut paths = vec![
		(p1, path(1, goal, &connections).len()),
		(p2, path(2, goal, &connections).len()),
		(p3, path(3, goal, &connections).len()),
	];

	// Three points is not enough to find an unique solution, we need to add more paths to the list
	// by looking for paths from 1,2,3 to 4..20 that give an unique solution so we can add them to
	// find the real solution.
	for id in 4..20 {
		// Simple check so that my tests pass
		if !input.contains_key(&id) {
			continue;
		}

		let paths2 = vec![
			(p1, path(1, id, &connections).len()),
			(p2, path(2, id, &connections).len()),
			(p3, path(3, id, &connections).len()),
		];
		let res = solutions(&paths2);
		if res.len() == 1 {
			paths.push((res[0], path(id, goal, &connections).len()));
		}
	}

	let res = solutions(&paths).first().cloned().unwrap();
	format!("{},{}", res.0, res.1)
}

pub fn part2(input: &HashMap<u32, HashSet<u32>>) -> String {
	solve2(input, Point(47, 30), Point(29, 59), Point(56, 35), 2026)
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE)), 6);
	}

	#[test]
	fn example_part2() {
		assert_eq!(
			solve2(&parse_input(EXAMPLE), Point(11, 20), Point(10, 22), Point(12, 20), 7),
			"12,22"
		);
	}
}
