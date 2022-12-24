use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashSet},
	rc::Rc,
};

use wasm_bindgen::prelude::*;

type Map = Vec<Vec<Vec<char>>>;

fn parse(input: &str) -> Map {
	let mut result = Map::new();
	for l in input.lines() {
		let row = l
			.chars()
			.map(|c| if c != '.' { vec![c] } else { vec![] })
			.collect();
		result.push(row);
	}
	result
}

fn wrap_coor(r: usize, c: usize, n: usize, m: usize) -> (usize, usize) {
	((r + n - 3) % (n - 2) + 1, (c + m - 3) % (m - 2) + 1)
}

fn available_moves(r: usize, c: usize, n: usize) -> Vec<(usize, usize)> {
	if r == 0 {
		vec![(1, c), (r, c)]
	} else if r == n - 1 {
		vec![(r - 1, c), (r, c)]
	} else {
		vec![(r - 1, c), (r, c - 1), (r, c + 1), (r + 1, c), (r, c)]
	}
}

fn move_bliz(map: &Map) -> Map {
	let mut new = vec![vec![vec![]; map[0].len()]; map.len()];
	for (r, row) in map.iter().enumerate() {
		for (c, v) in row.iter().enumerate() {
			for b in v {
				let (mut i, mut j) = match b {
					'#' => (r, c),
					'^' => (r - 1, c),
					'v' => (r + 1, c),
					'>' => (r, c + 1),
					'<' => (r, c - 1),
					_ => panic!("Invalid character"),
				};
				if *b != '#' {
					(i, j) = wrap_coor(i, j, map.len(), map[0].len());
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
		for (r, c) in available_moves(row, col, map.len()) {
			if !new[r][c].is_empty() || visited.contains(&(time + 1, r, c)) {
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
	let map = parse(input);
	let end = (map.len() - 1, map[0].len() - 2);
	Ok(find_path(map, (0, 1), end).unwrap().0.to_string())
}

#[wasm_bindgen(js_name = day24_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let map = parse(input);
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
