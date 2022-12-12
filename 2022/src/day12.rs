use std::{cmp::Reverse, collections::BinaryHeap};

use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Grid {
	pub grid: Vec<Vec<usize>>,
	pub start: (usize, usize),
	pub end: (usize, usize),
}
impl Grid {
	fn new(input: &str) -> Result<Grid, String> {
		let mut result = Grid::default();
		for (i, l) in input.lines().enumerate() {
			let mut h = Vec::new();
			for (j, c) in l.chars().enumerate() {
				h.push(match c {
					'S' => {
						result.start = (i, j);
						0
					}
					'E' => {
						result.end = (i, j);
						25
					}
					'a'..='z' => c as usize - 'a' as usize,
					_ => return Err(format!("Invalid character {}", c)),
				});
			}
			result.grid.push(h);
		}
		Ok(result)
	}

	fn path(&self, start: &[(usize, usize)]) -> Option<usize> {
		let mut visited = vec![vec![None; self.grid[0].len()]; self.grid.len()];
		let mut q = BinaryHeap::new();
		for s in start {
			q.push(Reverse((0, *s)));
		}
		while let Some(Reverse((cost, (i, j)))) = q.pop() {
			if visited[i][j].is_some() {
				continue;
			}
			visited[i][j] = Some(cost);
			for (y, x) in [
				(i + 1, j),
				(i, j + 1),
				(i, j.wrapping_sub(1)),
				(i.wrapping_sub(1), j),
			] {
				if (0..visited.len()).contains(&y)
					&& (0..visited[0].len()).contains(&x)
					&& self.grid[i][j] + 1 >= self.grid[y][x]
					&& visited[y][x].is_none()
				{
					q.push(Reverse((cost + 1, (y, x))));
				}
			}
		}
		visited[self.end.0][self.end.1]
	}
}

#[wasm_bindgen(js_name = day12_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let grid = Grid::new(input)?;
	Ok(grid
		.path(&[grid.start])
		.ok_or("No path from start to end")?
		.to_string())
}

#[wasm_bindgen(js_name = day12_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let grid = Grid::new(input)?;
	let mut start = Vec::new();
	for (i, l) in grid.grid.iter().enumerate() {
		for (j, h) in l.iter().enumerate() {
			if *h == 0 {
				start.push((i, j));
			}
		}
	}
	Ok(grid
		.path(&start)
		.ok_or("No path from start to end")?
		.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(12);
		assert_eq!(part_one(&input), Ok("472".into()));
		assert_eq!(part_two(&input), Ok("465".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(12);
		assert_eq!(part_one(&input), Ok("31".into()));
		assert_eq!(part_two(&input), Ok("29".into()));
	}
}
