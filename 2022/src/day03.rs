use std::collections::HashSet;

use wasm_bindgen::prelude::*;
fn score(c: u8) -> u32 {
	if c as u32 >= 'a' as u32 {
		c as u32 - 'a' as u32 + 1
	} else {
		c as u32 - 'A' as u32 + 27
	}
}
#[wasm_bindgen(js_name = day03_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let mut result: u32 = 0;
	for l in input.lines() {
		let (s1, s2) = l.split_at(l.chars().count() / 2);
		println!("{} == {}", s1, s2);
		'outer: for c in s1.bytes() {
			for k in s2.bytes() {
				if c == k {
					result += score(c);
					break 'outer;
				}
			}
		}
	}
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day03_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut lines = input.lines();
	let mut result: u32 = 0;
	while let (Some(s1), Some(s2), Some(s3)) = (lines.next(), lines.next(), lines.next()) {
		let h1: HashSet<u8> = HashSet::from_iter(s1.bytes());
		let h2 = HashSet::from_iter(s2.bytes());
		let h3 = HashSet::from_iter(s3.bytes());
		let c = h1
			.intersection(&h2)
			.cloned()
			.collect::<HashSet<u8>>()
			.intersection(&h3)
			.cloned()
			.next()
			.unwrap();
		result += score(c);
	}
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(3);
		assert_eq!(part_one(&input), Ok("7568".into()));
		assert_eq!(part_two(&input), Ok("2780".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(3);
		assert_eq!(part_one(&input), Ok("157".into()));
		assert_eq!(part_two(&input), Ok("70".into()));
	}
}
