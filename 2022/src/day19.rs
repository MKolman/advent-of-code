use wasm_bindgen::prelude::*;

// Trim number of states to this number. This is
// compenstating for the fact that I don't have
// a perfect ordering function for states so I
// have to keep a few thousand around to find
// the best final solution. If the output is
// not correct for your case try to make it
// bigger. This will make it more accurate
const MAX_SIZE: usize = 1 << 10;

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
	pub fn sort_key(&self, time: usize) -> usize {
		((self.resources[3] + self.robots[3] * time) << 20) +  // More geodes
			((self.resources[2] + self.robots[2] * time) << 10) + // More obsidian
			self.resources[1] + self.robots[1] * time // More clay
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

fn progress_minute(states: Vec<State>, rules: &Rules, time: usize) -> Vec<State> {
	let mut tmp: Vec<_> = states.into_iter().flat_map(|s| s.fork(rules)).collect();
	tmp.sort_by_cached_key(|v| v.sort_key(time));
	tmp.dedup();
	tmp.into_iter().rev().take(MAX_SIZE).collect()
}

fn solve_queue(input: &str, time: usize, lim: Option<usize>) -> Result<Vec<usize>, String> {
	let data = parse(input)?;
	let lim = lim.unwrap_or(data.len()).min(data.len());

	Ok(data[0..lim]
		.iter()
		.map(|rules| solve_single(rules, time))
		.collect())
}
fn solve_single(rules: &Rules, time: usize) -> usize {
	let mut states = vec![State {
		robots: [1, 0, 0, 0],
		resources: [0, 0, 0, 0],
	}];
	for minute in 0..time {
		states = progress_minute(states, rules, time - minute);
	}
	states.iter().map(|s| s.resources[3]).max().unwrap()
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

	#[test]
	fn test_simple() {
		let simple_rule: Rules = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [23, 0, 0, 0]];
		assert_eq!(solve_single(&simple_rule, 24), 52);
	}

	#[test]
	#[should_panic]
	fn test_broken() {
		// This test case should return 52 but it instead returns 0, because my solution is bad
		let complex_rule: Rules = [[1, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0], [23, 0, 0, 0]];
		assert_eq!(solve_single(&complex_rule, 24), 52);
	}
}
