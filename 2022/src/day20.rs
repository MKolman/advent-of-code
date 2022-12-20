use wasm_bindgen::prelude::*;

fn parse(input: &str) -> Result<Vec<i64>, String> {
	Ok(input.lines().map(|c| c.parse().unwrap()).collect())
}
fn mix(mut data: Vec<i64>, times: usize) -> i64 {
	let n = data.len();
	let mut original_pos: Vec<usize> = (0..data.len()).collect();
	for _ in 0..times {
		for i in 0..data.len() {
			let cur = original_pos.iter().position(|c| *c == i).unwrap();
			let tmp = data[cur];
			let v = tmp.rem_euclid((n - 1) as i64) as usize;
			for i in cur..cur + v {
				data.swap(i % n, (i + 1) % n);
				original_pos.swap(i % n, (i + 1) % n);
			}
		}
	}
	let zero = data.iter().position(|n| *n == 0).unwrap();
	data[(zero + 1000) % n] + data[(zero + 2000) % n] + data[(zero + 3000) % n]
}
#[wasm_bindgen(js_name = day20_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let data = parse(input)?;
	Ok(mix(data, 1).to_string())
}

#[wasm_bindgen(js_name = day20_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut data = parse(input)?;
	data = data.into_iter().map(|v| v * 811589153).collect();

	Ok(mix(data, 10).to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(20);
		assert_eq!(part_one(&input), Ok("16533".into()));
		assert_eq!(part_two(&input), Ok("4789999181006".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(20);
		assert_eq!(part_one(&input), Ok("3".into()));
		assert_eq!(part_two(&input), Ok("1623178306".into()));
	}
}
