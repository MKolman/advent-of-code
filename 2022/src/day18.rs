use std::collections::HashSet;

use wasm_bindgen::prelude::*;

fn parse(input: &str) -> Result<Vec<(usize, usize, usize)>, String> {
	let data = input
		.lines()
		.map(|l| l.split(','))
		.map(|mut s| {
			Some((
				s.next()?.parse().ok()?,
				s.next()?.parse().ok()?,
				s.next()?.parse().ok()?,
			))
		})
		.collect::<Option<Vec<(usize, usize, usize)>>>();
	Ok(data.unwrap())
}

#[wasm_bindgen(js_name = day18_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let points: HashSet<(usize, usize, usize)> = parse(input)?.into_iter().collect();
	let mut result = 0;
	for &(x, y, z) in &points {
		for p in &[
			(x + 1, y, z),
			(x.wrapping_sub(1), y, z),
			(x, y + 1, z),
			(x, y.wrapping_sub(1), z),
			(x, y, z + 1),
			(x, y, z.wrapping_sub(1)),
		] {
			result += !points.contains(p) as i64;
		}
	}
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day18_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let points = parse(input)?;
	let maxx = points.iter().map(|p| p.0).max().ok_or("No points")? + 3;
	let maxy = points.iter().map(|p| p.1).max().ok_or("No points")? + 3;
	let maxz = points.iter().map(|p| p.2).max().ok_or("No points")? + 3;
	let mut map = vec![vec![vec![0; maxz]; maxy]; maxx];
	for &(x, y, z) in &points {
		map[x + 1][y + 1][z + 1] = 1;
	}

	let mut result = 0;
	let mut stack = vec![(maxx - 1, maxy - 1, maxz - 1)];
	while let Some((x, y, z)) = stack.pop() {
		for &(a, b, c) in &[
			(x + 1, y, z),
			(x.wrapping_sub(1), y, z),
			(x, y + 1, z),
			(x, y.wrapping_sub(1), z),
			(x, y, z + 1),
			(x, y, z.wrapping_sub(1)),
		] {
			if a >= maxx || b >= maxy || c >= maxz {
				continue;
			}
			let v = map[a][b][c];
			result += (v == 1) as usize;
			if v == 0 {
				map[a][b][c] = 2;
				stack.push((a, b, c));
			}
		}
	}
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(18);
		assert_eq!(part_one(&input), Ok("4308".into()));
		assert_eq!(part_two(&input), Ok("2540".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(18);
		assert_eq!(part_one(&input), Ok("64".into()));
		assert_eq!(part_two(&input), Ok("58".into()));
	}
}
