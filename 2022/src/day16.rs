use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashMap, HashSet},
};

use wasm_bindgen::prelude::*;

type Cave = Vec<(usize, Vec<usize>)>;
fn parse(input: &str) -> Result<Cave, String> {
	let mut tmp = Vec::new();
	for mut line in input.lines() {
		line = line.strip_prefix("Valve ").unwrap();
		let key = line.get(0..=1).unwrap();
		line = line
			.get(2..)
			.unwrap()
			.strip_prefix(" has flow rate=")
			.unwrap();
		let mut flow = 0;
		while matches!(line.chars().next(), Some('0'..='9')) {
			flow *= 10;
			flow += line.chars().next().unwrap() as usize - '0' as usize;
			line = line.get(1..).unwrap()
		}

		line = line
			.strip_prefix("; tunnels lead to valves ")
			.unwrap_or_else(|| line.strip_prefix("; tunnel leads to valve ").unwrap());
		let tunnels: Vec<_> = line.split(", ").collect();
		tmp.push((key, flow, tunnels));
	}
	tmp.sort();
	let names: HashMap<&str, usize> = tmp
		.iter()
		.enumerate()
		.map(|(i, (name, _, _))| (*name, i))
		.collect();
	let mut result = Cave::new();
	for (_, flow, path) in tmp {
		result.push((flow, path.iter().map(|n| names[n]).collect()));
	}
	Ok(result)
}

// How much flow can we produce in `time` if valves in bitmap `opened` have already been open and we're at valve `loc`
fn dfs(
	flows: &Vec<usize>,
	dist: &Vec<Vec<usize>>,
	time: usize,
	loc: usize,
	opened: usize,
) -> usize {
	let mut result = 0;
	for (i, (flow, d)) in flows.iter().zip(&dist[loc]).enumerate() {
		if (time > *d) && (opened & (1 << i) == 0) {
			result = result
				.max(flow * (time - d - 1) + dfs(flows, dist, time - d - 1, i, opened | (1 << i)));
		}
	}
	result
}

// Find the distance between two valves
fn get_dist(cave: &Cave, start: usize, end: usize) -> Result<usize, String> {
	let mut q = BinaryHeap::new();
	q.push(Reverse((0, start)));
	let mut visited = HashSet::new();
	while let Some(Reverse((cost, loc))) = q.pop() {
		if loc == end {
			return Ok(cost);
		}
		if visited.contains(&loc) {
			continue;
		}
		visited.insert(loc);
		for n in &cave[loc].1 {
			if !visited.contains(n) {
				q.push(Reverse((cost + 1, *n)))
			}
		}
	}
	Err("Not connected".into())
}

// Reduce condenses the graph by removing all valves where flow rate = 0.
fn reduce(cave: &Cave) -> Result<(Vec<Vec<usize>>, Vec<usize>), String> {
	let mut interesting = vec![0];
	let mut flows = vec![cave[0].0];
	for (i, &(flow, _)) in cave.iter().enumerate() {
		if flow > 0 {
			interesting.push(i);
			flows.push(flow);
		}
	}
	let mut dist = vec![vec![0; flows.len()]; flows.len()];
	for (i, &start) in interesting.iter().enumerate() {
		for (j, &end) in interesting.iter().enumerate() {
			if i == j {
				continue;
			}
			let d = get_dist(cave, start, end)?;
			dist[i][j] = d;
			dist[j][i] = d;
		}
	}

	Ok((dist, flows))
}

#[wasm_bindgen(js_name = day16_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (dist, flows) = &reduce(&parse(input)?)?;
	Ok(dfs(flows, dist, 30, 0, 1).to_string())
}

#[wasm_bindgen(js_name = day16_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (dist, flows) = &reduce(&parse(input)?)?;
	let mut result = 0;
	let all = (1 << flows.len()) - 1;
	// opened is a bitmask of valves that I will go to. Elephant will go to valves opened^all.
	for mut opened in 0..=all / 4 {
		opened <<= 1;
		result = result
			.max(dfs(flows, dist, 26, 0, opened | 1) + dfs(flows, dist, 26, 0, (opened ^ all) | 1));
	}
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(16);
		assert_eq!(part_one(&input), Ok("1915".into()));
		assert_eq!(part_two(&input), Ok("2772".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(16);
		assert_eq!(part_one(&input), Ok("1651".into()));
		assert_eq!(part_two(&input), Ok("1707".into()));
	}
}
