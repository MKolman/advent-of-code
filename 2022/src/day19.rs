use wasm_bindgen::prelude::*;

// Trim number of states to this number. This is
// compenstating for the fact that I don't have
// a perfect ordering function for states so I
// have to keep a few thousand around to find
// the best final solution. If the output is
// is not correct for your test case try to
// increase this numer and see if it works
const MAX_SIZE: usize = 1 << 12;

// Store Robots or Resources in order:
// ore, clay, obsidian, geode
type Store = [usize; 4];

// How many resources needed for each robot
type Rules = [Store; 4];

fn int(s: &str) -> Result<usize, String> {
	s.parse().map_err(|_| format!("Can't parse {}", s))
}

fn parse(input: &str) -> Result<Vec<Rules>, String> {
	let mut result = Vec::new();
	for l in input.lines() {
		let words = l.split_whitespace().collect::<Vec<_>>();
		result.push([
			[int(words[6])?, 0, 0, 0],
			[int(words[12])?, 0, 0, 0],
			[int(words[18])?, int(words[21])?, 0, 0],
			[int(words[27])?, 0, int(words[30])?, 0],
		])
	}
	Ok(result)
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct State {
	pub robots: Store,
	pub resources: Store,
}

impl State {
	// My attempt at figuring out what's important for a
	// state to remain relevant
	// TODO: maybe introduce time?
	pub fn sort_key(&self) -> [usize; 5] {
		[
			self.resources[3], // More geodes
			self.robots[3],    // More geode robots
			self.robots[2],    // More obsidian robots
			self.resources[2], // More obsidian
			self.robots[1],    // More clay robots
		]
	}

	// Fork current state into all possible states next minute
	fn fork(mut self, rules: &Rules) -> Vec<State> {
		let mut can_build = Vec::new();
		// Which robots can we build
		for (k, v) in rules.iter().enumerate() {
			if v.iter()
				.enumerate()
				.all(|(kind, amount)| self.resources[kind] >= *amount)
			{
				can_build.push(k);
			}
		}
		// Robots gather resources
		for (k, v) in self.robots.iter().enumerate() {
			self.resources[k] += v;
		}
		let mut result = Vec::new();

		// Build any one robot possible
		for kind in can_build {
			let mut new = self.clone();
			new.robots[kind] += 1;
			for (res, amount) in rules[kind].iter().enumerate() {
				new.resources[res] -= amount;
			}
			result.push(new);
		}
		// Don't build a robot this minute
		result.push(self);
		result
	}
}

fn progress_minute(states: Vec<State>, rules: &Rules) -> Vec<State> {
	let mut tmp: Vec<_> = states.into_iter().flat_map(|s| s.fork(rules)).collect();
	tmp.sort_by_cached_key(|v| v.sort_key());
	tmp.into_iter().rev().take(MAX_SIZE).collect()
}

fn solve_queue(input: &str, time: usize, lim: Option<usize>) -> Result<Vec<usize>, String> {
	let data = parse(input)?;
	let lim = lim.unwrap_or(data.len());
	let mut robots = Store::default();
	let resources = Store::default();
	robots[0] = 1;

	let mut total = Vec::new();
	for rules in data[0..lim.min(data.len())].iter() {
		let mut states = vec![State { robots, resources }];
		for _ in 0..time {
			states = progress_minute(states, rules);
		}
		let result = states.iter().map(|s| s.resources[3]).max().unwrap();
		total.push(result);
	}

	Ok(total)
}

#[wasm_bindgen(js_name = day19_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	Ok(solve_queue(input, 24, None)?
		.into_iter()
		.enumerate()
		.map(|(i, v)| (i + 1) * v)
		.sum::<usize>()
		.to_string())
}

#[wasm_bindgen(js_name = day19_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	Ok(solve_queue(input, 32, Some(3))?
		.into_iter()
		.product::<usize>()
		.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(19);
		assert_eq!(part_one(&input), Ok("790".into()));
		assert_eq!(part_two(&input), Ok("7350".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(19);
		assert_eq!(part_one(&input), Ok("33".into()));
		assert_eq!(part_two(&input), Ok("3472".into()));
	}
}
