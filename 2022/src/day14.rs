use wasm_bindgen::prelude::*;

type Cave = Vec<Vec<bool>>;

fn step(cur: &(usize, usize), goal: &(usize, usize)) -> (usize, usize) {
	match (cur, goal) {
		((x, y), (a, b)) if a == x && y < b => (*x, y + 1),
		((x, y), (a, _)) if a == x => (*x, y - 1),
		((x, y), (a, b)) if x < a && b == y => (x + 1, *y),
		((x, y), (_, b)) if b == y => (x - 1, *y),
		(cur, goal) => panic!("Cannot move {:?} to {:?}", cur, goal),
	}
}
fn parse_line(line: &str) -> Result<Vec<(usize, usize)>, String> {
	line.split(" -> ")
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
		.collect::<Result<Vec<_>, String>>()
}

fn expand(points: &[(usize, usize)]) -> Vec<(usize, usize)> {
	let mut result = vec![points[0]];
	for p in points.iter().skip(1) {
		while p != result.last().unwrap() {
			result.push(step(result.last().unwrap(), p));
		}
		result.push(*p);
	}
	result
}

fn parse(input: &str) -> Result<(Cave, usize), String> {
	let points = input
		.lines()
		.map(parse_line)
		.collect::<Result<Vec<Vec<(usize, usize)>>, String>>()?;

	let depth = points.iter().flatten().map(|(_, y)| *y).max().unwrap();

	let mut cave = vec![vec![false; 1000]; depth + 2];
	for (x, y) in points.iter().flat_map(|p| expand(p)) {
		cave[y][x] = true;
	}

	Ok((cave, depth))
}

fn drop(cave: &Cave, mut start: (usize, usize)) -> (usize, usize) {
	let depth = cave.len();
	while start.1 < depth - 1 {
		start = match (
			cave[start.1 + 1][start.0],
			cave[start.1 + 1][start.0 - 1],
			cave[start.1 + 1][start.0 + 1],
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
		let sand = drop(&cave, (500, 0));
		if sand.1 >= depth {
			return Ok(result.to_string());
		}
		result += 1;
		cave[sand.1][sand.0] = true;
	}
}

#[wasm_bindgen(js_name = day14_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (mut cave, _) = parse(input)?;
	let mut result = 0;
	loop {
		let sand = drop(&cave, (500, 0));
		result += 1;
		if sand == (500, 0) {
			return Ok(result.to_string());
		}
		cave[sand.1][sand.0] = true;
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
