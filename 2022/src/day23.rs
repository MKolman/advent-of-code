use std::collections::HashMap;

use wasm_bindgen::prelude::*;

#[derive(Debug, Default)]
struct Elf {
	pub x: i64,
	pub y: i64,
	pub next_move: Option<(i64, i64)>,
}
impl Elf {
	pub fn next_move(&mut self, nei: &[bool], move_order: &[char]) -> Option<(i64, i64)> {
		if nei.iter().all(|b| *b) {
			return None;
		}
		self.next_move = None;
		for m in move_order {
			match m {
				'N' if nei[0] && nei[1] && nei[2] => {
					self.next_move = Some((self.x, self.y - 1));
					break;
				}
				'E' if nei[2] && nei[3] && nei[4] => {
					self.next_move = Some((self.x + 1, self.y));
					break;
				}
				'S' if nei[4] && nei[5] && nei[6] => {
					self.next_move = Some((self.x, self.y + 1));
					break;
				}
				'W' if nei[6] && nei[7] && nei[8] => {
					self.next_move = Some((self.x - 1, self.y));
					break;
				}
				_ => {}
			}
		}
		self.next_move
	}

	pub fn step(&mut self) {
		if let Some((x, y)) = self.next_move {
			self.x = x;
			self.y = y;
		}
		self.next_move = None;
	}
}

type Coor = HashMap<(i64, i64), usize>;
#[derive(Debug, Default)]
struct Map {
	pub elv: Vec<Elf>,
	pub pos: Coor,
	pub move_order: Vec<char>,
}
impl Map {
	pub fn insert(&mut self, x: i64, y: i64) {
		self.elv.push(Elf {
			x,
			y,
			next_move: None,
		});
		self.pos.insert((x, y), self.elv.len() - 1);
	}

	pub fn step(&mut self) -> usize {
		let mut moving_to: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
		for i in 0..self.elv.len() {
			let nei = &self.nei(self.elv[i].x, self.elv[i].y);
			let pos = self.elv[i].next_move(nei, &self.move_order);
			if let Some(pos) = pos {
				moving_to.entry(pos).or_default().push(i);
			}
		}
		let mut count = 0;
		for v in moving_to.values() {
			if v.len() == 1 {
				count += 1;
				self.step_elf(v[0]);
			}
		}
		self.move_order.rotate_left(1);
		count
	}

	fn step_elf(&mut self, i: usize) {
		self.pos.remove(&(self.elv[i].x, self.elv[i].y));
		self.elv[i].step();
		self.pos.insert((self.elv[i].x, self.elv[i].y), i);
	}

	fn nei(&self, x: i64, y: i64) -> Vec<bool> {
		vec![
			!self.pos.contains_key(&(x - 1, y - 1)),
			!self.pos.contains_key(&(x, y - 1)),
			!self.pos.contains_key(&(x + 1, y - 1)),
			!self.pos.contains_key(&(x + 1, y)),
			!self.pos.contains_key(&(x + 1, y + 1)),
			!self.pos.contains_key(&(x, y + 1)),
			!self.pos.contains_key(&(x - 1, y + 1)),
			!self.pos.contains_key(&(x - 1, y)),
			!self.pos.contains_key(&(x - 1, y - 1)),
		]
	}
	pub fn square(&self) -> i64 {
		let r = self.elv.iter().map(|e| e.x).max().unwrap();
		let l = self.elv.iter().map(|e| e.x).min().unwrap();
		let u = self.elv.iter().map(|e| e.y).min().unwrap();
		let d = self.elv.iter().map(|e| e.y).max().unwrap();
		(d - u + 1) * (r - l + 1) - self.elv.len() as i64
	}
}

fn parse(input: &str) -> Result<Map, String> {
	let mut map = Map::default();
	for (y, l) in input.lines().enumerate() {
		for (x, c) in l.chars().enumerate() {
			if c == '#' {
				map.insert(x as i64, y as i64);
			}
		}
	}
	map.move_order = vec!['N', 'S', 'W', 'E'];
	Ok(map)
}

#[wasm_bindgen(js_name = day23_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let mut map = parse(input)?;
	for _ in 0..10 {
		map.step();
	}
	Ok(map.square().to_string())
}

#[wasm_bindgen(js_name = day23_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut map = parse(input)?;
	for i in 1.. {
		if map.step() == 0 {
			return Ok(i.to_string());
		}
	}
	panic!("got out of non-breakable infinite loop");
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(23);
		assert_eq!(part_one(&input), Ok("3931".into()));
		assert_eq!(part_two(&input), Ok("944".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(23);
		assert_eq!(part_one(&input), Ok("110".into()));
		assert_eq!(part_two(&input), Ok("20".into()));
	}
}
