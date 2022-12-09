use std::collections::HashSet;

use wasm_bindgen::prelude::*;

fn parse_input(input: &str) -> Result<Vec<(char, usize)>, String> {
	input
		.lines()
		.map(|l| l.split(' '))
		.map(|mut c| -> Result<(char, usize), String> {
			Ok((
				c.next().unwrap().chars().next().ok_or("Empty line")?,
				c.next()
					.ok_or("Line too short")?
					.parse::<usize>()
					.map_err(|_| "Invalid number")?,
			))
		})
		.collect()
}

fn follow(t: &(i32, i32), h: &(i32, i32)) -> (i32, i32) {
	if std::cmp::max((t.0 - h.0).abs(), (t.1 - h.1).abs()) <= 1 {
		return *t;
	}
	(h.0.clamp(t.0 - 1, t.0 + 1), h.1.clamp(t.1 - 1, t.1 + 1))
}

fn slide(h: &(i32, i32), d: char) -> Result<(i32, i32), String> {
	Ok(match d {
		'U' => (h.0, h.1 + 1),
		'D' => (h.0, h.1 - 1),
		'R' => (h.0 + 1, h.1),
		'L' => (h.0 - 1, h.1),
		_ => return Err(format!("Unknown direction {}", d)),
	})
}

#[wasm_bindgen(js_name = day09_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let moves = parse_input(input)?;
	let mut visited = HashSet::new();
	let mut h: (i32, i32) = (0, 0);
	let mut t = (0, 0);
	visited.insert(t);
	for (d, n) in moves {
		for _ in 0..n {
			h = slide(&h, d)?;
			t = follow(&t, &h);
			visited.insert(t);
		}
	}
	Ok(visited.len().to_string())
}

#[wasm_bindgen(js_name = day09_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let moves = parse_input(input)?;
	let mut visited = HashSet::new();
	let mut snake = [(0, 0); 10];
	for (d, n) in moves {
		for _ in 0..n {
			snake[0] = slide(&snake[0], d)?;
			for i in 1..10 {
				snake[i] = follow(&snake[i], &snake[i - 1]);
			}
			visited.insert(snake[9]);
		}
	}
	Ok(visited.len().to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(9);
		assert_eq!(part_one(&input), Ok("6391".into()));
		assert_eq!(part_two(&input), Ok("2593".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(9);
		assert_eq!(part_one(&input), Ok("88".into()));
		assert_eq!(part_two(&input), Ok("36".into()));
	}
}
