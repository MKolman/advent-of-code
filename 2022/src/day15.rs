use std::collections::HashSet;

use wasm_bindgen::prelude::*;

type Signal = Vec<((i64, i64), (i64, i64))>;

fn parse_num(num: &str) -> Result<i64, String> {
	num.trim_matches(&['x', 'y', '=', ':', ','] as &[_])
		.parse()
		.map_err(|e| format!("Could not parse {}: {:?}", num, e))
}

fn parse(input: &str) -> Result<Signal, String> {
	let mut result = Signal::new();
	for l in input.lines() {
		let parts: Vec<&str> = l.split_whitespace().collect();
		let sensor = (parse_num(parts[2])?, parse_num(parts[3])?);
		let beacon = (parse_num(parts[8])?, parse_num(parts[9])?);
		result.push((sensor, beacon));
	}
	Ok(result)
}

fn get_empty(sensor: &(i64, i64), beacon: &(i64, i64), y: i64) -> Option<(i64, i64)> {
	let dist = (sensor.0 - beacon.0).abs() + (sensor.1 - beacon.1).abs();
	match dist - (sensor.1 - y).abs() {
		n if n < 0 => None,
		n => Some((sensor.0 - n, sensor.0 + n)),
	}
}

fn calc_hidden(cover: &[(i64, i64)]) -> i64 {
	let mut events: Vec<_> = cover
		.iter()
		.flat_map(|(start, end)| [(*start, 1), (end + 1, -1)])
		.collect();
	events.sort();
	let mut count = 0;
	let mut covered = 0;
	let mut prev = 0;
	for (l, t) in events {
		if covered > 0 {
			count += l - prev;
		}
		prev = l;
		covered += t;
	}
	count
}

fn find_hidden(cover: &[(i64, i64)], lims: &(i64, i64)) -> Option<i64> {
	let mut events: Vec<_> = cover
		.iter()
		.flat_map(|(start, end)| [(*start, -1), (end + 1, 1)])
		.collect();
	events.sort();
	let mut covered = 0;
	for (l, t) in events {
		covered += t;
		if covered == 0 && l >= lims.0 && l <= lims.1 {
			return Some(l);
		}
	}
	None
}

#[wasm_bindgen(js_name = day15_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let signal = parse(input)?;
	let y = if signal.len() == 14 { 10 } else { 2000000 };
	let hidden: Vec<_> = signal
		.iter()
		.filter_map(|(s, b)| get_empty(s, b, y))
		.collect();
	let beac = signal
		.iter()
		.filter_map(|(_, b)| if b.1 == y { Some(b.0) } else { None })
		.collect::<HashSet<i64>>();

	let result = calc_hidden(&hidden) - beac.len() as i64;
	Ok(result.to_string())
}

#[wasm_bindgen(js_name = day15_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let signal = parse(input)?;
	let ymax = if signal.len() == 14 { 20 } else { 4000000 };
	for y in 0..=ymax {
		let hidden: Vec<_> = signal
			.iter()
			.filter_map(|(s, b)| get_empty(s, b, y))
			.collect();
		if let Some(x) = find_hidden(&hidden, &(0, ymax)) {
			return Ok((x * 4000000 + y).to_string());
		}
	}

	Err("Not found".into())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(15);
		assert_eq!(part_one(&input), Ok("4737443".into()));
		assert_eq!(part_two(&input), Ok("11482462818989".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(15);
		assert_eq!(part_one(&input), Ok("26".into()));
		assert_eq!(part_two(&input), Ok("56000011".into()));
	}

	#[test]
	fn test_get_empty() {
		assert_eq!(get_empty(&(0, 0), &(1, 0), 0), Some((-1, 1)));
		assert_eq!(get_empty(&(0, 0), &(1, 0), 1), Some((0, 0)));
		assert_eq!(get_empty(&(0, 0), &(5, 5), 10), Some((0, 0)));
	}
	#[test]
	fn test_calc_hidden() {
		assert_eq!(calc_hidden(&[(10, 20)]), 11);
		assert_eq!(calc_hidden(&[(10, 20), (10, 20)]), 11);
		assert_eq!(calc_hidden(&[(10, 15), (10, 20)]), 11);
		assert_eq!(calc_hidden(&[(12, 15), (10, 20)]), 11);
		assert_eq!(calc_hidden(&[(10, 11), (12, 20)]), 11);
		assert_eq!(calc_hidden(&[(10, 10), (12, 20)]), 10);
	}

	#[test]
	fn test_find_hidden() {
		assert_eq!(find_hidden(&[(10, 20)], &(10, 20)), None);
	}
}
