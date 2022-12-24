use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashSet},
	fmt::Display,
	rc::Rc,
};

use wasm_bindgen::prelude::*;
#[derive(PartialEq, Debug, Clone, Copy, Eq, PartialOrd, Ord)]
enum Dir {
	L,
	R,
	U,
	D,
	B,
}
impl Display for Dir {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Dir::L => write!(f, "<"),
			Dir::R => write!(f, ">"),
			Dir::U => write!(f, "^"),
			Dir::D => write!(f, "v"),
			Dir::B => write!(f, "#"),
		}
	}
}

type Map = Vec<Vec<Vec<Dir>>>;

fn parse(input: &str) -> Result<Map, String> {
	let mut result = Map::new();
	for l in input.lines() {
		let row = l
			.chars()
			.map(|c| match c {
				'#' => vec![Dir::B],
				'<' => vec![Dir::L],
				'>' => vec![Dir::R],
				'^' => vec![Dir::U],
				'v' => vec![Dir::D],
				_ => vec![],
			})
			.collect();
		result.push(row);
	}
	Ok(result)
}

fn wrap_coor(map: &Map, mut r: usize, mut c: usize) -> (usize, usize) {
	if r == 0 {
		r = map.len() - 2;
	}
	if r == map.len() - 1 {
		r = 1;
	}
	if c == 0 {
		c = map[r].len() - 2;
	}
	if c == map[r].len() - 1 {
		c = 1;
	}
	(r, c)
}

fn will_be_empty(map: &Map, r: usize, c: usize) -> bool {
	if r == 0 || r == map.len() - 1 {
		return true;
	}
	for (mut i, mut j, d) in &[
		(r - 1, c, Dir::D),
		(r, c - 1, Dir::R),
		(r, c + 1, Dir::L),
		(r + 1, c, Dir::U),
	] {
		(i, j) = wrap_coor(map, i, j);
		if map[i][j].contains(d) {
			return false;
		}
	}
	true
}

fn available_moves(map: &Map, r: usize, c: usize) -> Vec<(usize, usize)> {
	let mut moves = Vec::new();
	let candidates = if r == 0 {
		vec![(1, c)]
	} else if r == map.len() - 1 {
		vec![(r - 1, c)]
	} else {
		vec![(r - 1, c), (r, c - 1), (r, c + 1), (r + 1, c)]
	};
	for (i, j) in candidates {
		if i == 0 || j == 0 || i == map.len() - 1 || j == map[i].len() - 1 {
			continue;
		}
		if will_be_empty(map, i, j) {
			moves.push((i, j));
		}
	}
	if r == 0 || will_be_empty(map, r, c) {
		moves.push((r, c));
	}
	if r == map.len() - 2 && c == map[0].len() - 2 {
		moves.push((r + 1, c));
	}
	if r == 1 && c == 1 {
		moves.push((0, 1));
	}
	moves
}

fn move_bliz(map: &Map) -> Map {
	let mut new = vec![vec![vec![]; map[0].len()]; map.len()];
	for (r, row) in map.iter().enumerate() {
		for (c, v) in row.iter().enumerate() {
			for b in v {
				let (mut i, mut j) = match b {
					Dir::B => (r, c),
					Dir::U => (r - 1, c),
					Dir::D => (r + 1, c),
					Dir::R => (r, c + 1),
					Dir::L => (r, c - 1),
				};
				if *b != Dir::B {
					(i, j) = wrap_coor(map, i, j);
				}
				new[i][j].push(*b);
			}
		}
	}
	new
}

fn find_path(map: Map, start: (usize, usize), end: (usize, usize)) -> Option<(usize, Map)> {
	let mut q = BinaryHeap::new();
	let mut visited = HashSet::new();
	let mut maps = vec![Rc::new(map)];

	q.push(Reverse((0, start.0, start.1, maps[0].clone())));
	while let Some(Reverse((time, row, col, map))) = q.pop() {
		if time + 1 == maps.len() {
			maps.push(Rc::new(move_bliz(&maps[maps.len() - 1])));
		}
		let new = maps[time + 1].clone();
		if (row, col) == end {
			return Some((time, (*map).clone()));
		}
		for (r, c) in available_moves(&map, row, col) {
			if visited.contains(&(time + 1, r, c)) {
				continue;
			}
			visited.insert((time + 1, r, c));
			q.push(Reverse((time + 1, r, c, new.clone())))
		}
	}
	None
}

#[wasm_bindgen(js_name = day24_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let map = parse(input)?;
	let end = (map.len() - 1, map[0].len() - 2);
	Ok(find_path(map, (0, 1), end).unwrap().0.to_string())
}

#[wasm_bindgen(js_name = day24_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let map = parse(input)?;
	let start = (0, 1);
	let end = (map.len() - 1, map[0].len() - 2);
	let (p1, map) = find_path(map, start, end).unwrap();
	let (p2, map) = find_path(map, end, start).unwrap();
	let (p3, _) = find_path(map, start, end).unwrap();
	Ok((p1 + p2 + p3).to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(24);
		assert_eq!(part_one(&input), Ok("305".into()));
		assert_eq!(part_two(&input), Ok("905".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(24);
		assert_eq!(part_one(&input), Ok("18".into()));
		assert_eq!(part_two(&input), Ok("54".into()));
	}
}
