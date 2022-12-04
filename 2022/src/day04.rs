use wasm_bindgen::prelude::*;
fn parse_input(input: &str) -> Vec<Vec<i64>> {
	input
		.lines()
		.map(|l| l.split(&[',', '-']).map(|n| n.parse().unwrap()).collect())
		.collect()
}
#[wasm_bindgen(js_name = day04_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	Ok(parse_input(input)
		.iter()
		.map(|l| ((l[0] <= l[2] && l[1] >= l[3]) || (l[0] >= l[2] && l[1] <= l[3])) as i64)
		.sum::<i64>()
		.to_string())
}

#[wasm_bindgen(js_name = day04_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	Ok(parse_input(input)
		.iter()
		.map(|l| (std::cmp::max(l[0], l[2]) <= std::cmp::min(l[1], l[3])) as i64)
		.sum::<i64>()
		.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(4);
		assert_eq!(part_one(&input), Ok("573".into()));
		assert_eq!(part_two(&input), Ok("867".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(4);
		assert_eq!(part_one(&input), Ok("2".into()));
		assert_eq!(part_two(&input), Ok("4".into()));
	}
}
