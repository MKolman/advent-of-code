use std::collections::HashSet;

use wasm_bindgen::prelude::*;

type Cave = HashSet<(usize, usize)>;

fn step(cur: &(usize, usize), goal: &(usize, usize)) -> (usize, usize) {
	match (cur, goal) {
		((x, y), (a, b)) if a == x && y < b => (*x, y + 1),
		((x, y), (a, _)) if a == x => (*x, y - 1),
		((x, y), (a, b)) if x < a && b == y => (x + 1, *y),
		((x, y), (_, b)) if b == y => (x - 1, *y),
		(cur, goal) => panic!("Cannot move {:?} to {:?}", cur, goal),
	}
}

fn parse(input: &str) -> Result<(Cave, usize), String> {
	let mut cave = Cave::new();
	let mut depth = 0;
	for line in input.lines() {
		let points: Vec<(usize, usize)> = line
			.split(" -> ")
			.map(|p| {
				let xy: Vec<_> = p.split(',').collect();
				Ok((
					xy[0]
						.parse()
						.map_err(|_| format!("Cannot parse {}", xy[0]))?,
					xy[1]
						.parse()
						.map_err(|_| format!("Cannot parse y coordinate {}", xy[1]))?,
				))
			})
			.collect::<Result<Vec<_>, String>>()?;
		let mut prev = *points.first().ok_or("Empty line")?;
		for p in points.iter().skip(1) {
			loop {
				depth = depth.max(prev.1);
				cave.insert(prev);
				if prev == *p {
					break;
				}
				prev = step(&prev, p);
			}
		}
	}
	Ok((cave, depth))
}

fn drop(cave: &Cave, depth: usize, mut start: (usize, usize)) -> (usize, usize) {
	while start.1 <= depth {
		start = match (
			cave.contains(&(start.0, start.1 + 1)),
			cave.contains(&(start.0 - 1, start.1 + 1)),
			cave.contains(&(start.0 + 1, start.1 + 1)),
		) {
			(false, _, _) => (start.0, start.1 + 1),
			(_, false, _) => (start.0 - 1, start.1 + 1),
			(_, _, false) => (start.0 + 1, start.1 + 1),
			_ => break,
		}
	}
	start
}

#[wasm_bindgen(js_name = day14_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (mut cave, depth) = parse(input)?;
	let mut result = 0;
	loop {
		let sand = drop(&cave, depth, (500, 0));
		if sand.1 >= depth {
			return Ok(result.to_string());
		}
		result += 1;
		cave.insert(sand);
	}
}

#[wasm_bindgen(js_name = day14_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (mut cave, depth) = parse(input)?;
	let mut result = 0;
	loop {
		let sand = drop(&cave, depth, (500, 0));
		result += 1;
		if sand == (500, 0) {
			return Ok(result.to_string());
		}
		cave.insert(sand);
	}
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(14);
		assert_eq!(part_one(&input), Ok("888".into()));
		assert_eq!(part_two(&input), Ok("26461".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(14);
		assert_eq!(part_one(&input), Ok("24".into()));
		assert_eq!(part_two(&input), Ok("93".into()));
	}
}
