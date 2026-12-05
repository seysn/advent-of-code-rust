use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
pub enum Button {
	Append(u32),
	Multiply(u32),
	Divide(u32),
	Replace(u32, u32),
	Octal,
	Backspace,
}

impl Button {
	fn new(s: &str) -> Self {
		let s = s.strip_circumfix('[', ']').unwrap();

		match s {
			"bksp" => Self::Backspace,
			"oct" => Self::Octal,
			s if let Some((from, to)) = s.split_once("->") => Self::Replace(from.parse().unwrap(), to.parse().unwrap()),
			s if let Some(i) = s.strip_prefix('/') => Self::Divide(i.parse().unwrap()),
			s if let Some(i) = s.strip_prefix('*') => Self::Multiply(i.parse().unwrap()),
			s => Self::Append(s.parse().unwrap()),
		}
	}
}

pub fn parse_input(input: &str) -> Vec<Button> {
	input.split(' ').map(Button::new).collect()
}

impl Button {
	fn press(&self, number: u32) -> u32 {
		let res = match self {
			Button::Append(i) => number * 10 + i,
			Button::Multiply(i) => number * i,
			Button::Divide(i) => number / i,
			Button::Replace(from, to) => {
				if number == 0 {
					if *from == 0 {
						*to
					} else {
						0
					}
				} else {
					let mut number = number;
					let mut res = 0;
					for i in 0..number.ilog10() + 1 {
						let n = number % 10;
						if n == *from {
							res += to * (10_u32.pow(i));
						} else {
							res += n * (10_u32.pow(i));
						}
						number /= 10;
					}
					res
				}
			}
			Button::Octal => format!("{number:o}").parse().unwrap(),
			Button::Backspace => number / 10,
		};

		if res > 9999 {
			number
		} else {
			res
		}
	}
}

pub fn part1(input: &[Button]) -> u32 {
	let mut res = HashSet::new();
	for button1 in input
		.iter()
		.filter(|button| matches!(button, Button::Append(_) | Button::Replace(0, _)))
	{
		let number1 = button1.press(0);
		res.insert(number1);

		for button2 in input {
			let number2 = button2.press(number1);
			res.insert(number2);

			for button3 in input {
				let number3 = button3.press(number2);
				res.insert(number3);
			}
		}
	}

	res.iter().sum()
}

pub fn part2(input: &[Button]) -> u32 {
	let mut res = HashSet::new();
	let mut queue: VecDeque<(Button, u32)> = input
		.iter()
		.filter_map(|button| match button {
			Button::Append(_) | Button::Replace(0, _) => Some((*button, 0)),
			_ => None,
		})
		.collect();

	while let Some((button, number)) = queue.pop_front() {
		let next_number = button.press(number);
		if res.insert(next_number) {
			for next_button in input {
				queue.push_back((*next_button, next_number));
			}
		}
	}

	res.iter().sum()
}

#[cfg(test)]
mod tests {
	use super::*;

	const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

	#[test]
	fn button_press() {
		assert_eq!(Button::Append(5).press(3), 35);
		assert_eq!(Button::Append(5).press(0), 5);
		assert_eq!(Button::Multiply(5).press(3), 15);
		assert_eq!(Button::Divide(5).press(15), 3);
		assert_eq!(Button::Replace(3, 5).press(303), 505);
		assert_eq!(Button::Octal.press(123), 173);
		assert_eq!(Button::Octal.press(173), 255);
		assert_eq!(Button::Backspace.press(123), 12);
		assert_eq!(Button::Backspace.press(12), 1);
		assert_eq!(Button::Backspace.press(1), 0);
		assert_eq!(Button::Multiply(2).press(8192), 8192);
	}

	#[test]
	fn example_part1() {
		assert_eq!(part1(&parse_input(EXAMPLE)), 4268);
	}

	#[test]
	fn example_part2() {
		assert_eq!(part2(&parse_input(EXAMPLE)), 35332647);
	}
}
