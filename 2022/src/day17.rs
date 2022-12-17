use wasm_bindgen::prelude::*;

type Map = Vec<[bool; 7]>;

fn get_rocks() -> Vec<Vec<Vec<bool>>> {
	vec![
		vec![vec![true, true, true, true]],
		vec![
			vec![false, true, false],
			vec![true, true, true],
			vec![false, true, false],
		],
		vec![
			vec![true, true, true],
			vec![false, false, true],
			vec![false, false, true],
		],
		vec![vec![true], vec![true], vec![true], vec![true]],
		vec![vec![true, true], vec![true, true]],
	]
}

fn valid_pos(map: &Map, rock: &[Vec<bool>], x: i64, y: i64) -> bool {
	if x < 0 || x as usize + rock[0].len() > map[0].len() || y < 0 {
		return false;
	}
	for (mut i, l) in rock.iter().enumerate() {
		if y + (i as i64) < 0 {
			return false;
		}
		i += y as usize;
		let Some(ml) = map.get(i) else {continue};
		for (mut j, c) in l.iter().enumerate() {
			if (x + j as i64) < 0 || (x as usize + j) + 1 > ml.len() {
				return false;
			}
			j += x as usize;
			if *c && ml[j] {
				return false;
			}
		}
	}
	true
}

fn insert(map: &mut Map, rock: &[Vec<bool>], x: i64, y: i64) {
	for (mut i, l) in rock.iter().enumerate() {
		i += y as usize;
		while i + 1 > map.len() {
			map.push([false; 7]);
		}
		let ml = map.get_mut(i).unwrap();
		for (mut j, &c) in l.iter().enumerate() {
			j += x as usize;
			if c {
				ml[j] = c;
			}
		}
	}
}

fn drop(
	map: &mut Map,
	rock: &[Vec<bool>],
	moves: &mut dyn Iterator<Item = char>,
) -> Result<(i64, i64), String> {
	let mut x = 2;
	let mut y = map.len() as i64 + 3;
	let mut result = (0, 0);
	if map.is_empty() {
		map.push([false; 7]);
	}
	loop {
		// prn_in(map, rock, x, y);
		let dx = match moves.next() {
			Some('>') => 1,
			Some('<') => -1,
			Some(c) => return Err(format!("Invalid character {}", c)),
			None => return Err("Ran out of moves".into()),
		};
		if valid_pos(map, rock, x + dx, y) {
			x += dx;
			result.0 += dx;
		}
		if !valid_pos(map, rock, x, y - 1) {
			break;
		}
		y -= 1;
		result.1 -= 1;
	}
	insert(map, rock, x, y);
	Ok(result)
}

#[wasm_bindgen(js_name = day17_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let mut map = vec![];
	let mut moves = input.lines().next().ok_or("Empty input")?.chars().cycle();
	let rocks = get_rocks();
	for i in 0..2022 {
		drop(&mut map, &rocks[i % rocks.len()], &mut moves)?;
	}
	Ok(map.len().to_string())
}

fn cycle(
	map: &mut Map,
	rocks: &[Vec<Vec<bool>>],
	moves: &mut dyn Iterator<Item = char>,
	period: usize,
) -> Result<Vec<(i64, i64)>, String> {
	(0..period)
		.map(|i| drop(map, &rocks[i % rocks.len()], moves))
		.collect()
}

fn find_period(
	map: &mut Map,
	rocks: &[Vec<Vec<bool>>],
	moves: &mut dyn Iterator<Item = char>,
	period: usize,
) -> Result<(u64, u64, u64), String> {
	cycle(map, rocks, moves, period)?;
	let base_height = map.len();
	let base = cycle(map, rocks, moves, period)?;
	let start_h = map.len() as u64;
	let mut i = 1;
	loop {
		let test = cycle(map, rocks, moves, period)?;
		if base == test {
			return Ok((
				base_height as u64,
				(map.len() as u64) - start_h,
				(i as u64) * (period as u64),
			));
		}
		i += 1;
	}
}

#[wasm_bindgen(js_name = day17_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let mut map = vec![];
	let moves = input.lines().next().ok_or("Empty input")?;
	let mut moves_iter = moves.chars().cycle();
	let rocks = get_rocks();

	let freq = rocks.len() * (moves.len() / 3);
	let repeat: u64 = 1000000000000 - freq as u64;

	let (first_height, period_height, period) =
		find_period(&mut map, &rocks, &mut moves_iter, freq)?;
	let mut result = first_height + period_height * (repeat / period);
	if repeat % period < (freq as u64) {
		return Err(format!(
			"I'm too lazy to fix this: {} < {}",
			repeat % period,
			freq
		));
	}
	let leftover = ((repeat % period) as usize) - freq;
	for i in 0..leftover {
		drop(&mut map, &rocks[i % rocks.len()], &mut moves_iter)?;
	}

	result += (map.len() as u64) - first_height - period_height;
	Ok(result.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(17);
		assert_eq!(part_one(&input), Ok("3177".into()));
		assert_eq!(part_two(&input), Ok("1565517241382".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(17);
		assert_eq!(part_one(&input), Ok("3068".into()));
		assert_eq!(part_two(&input), Ok("1514285714288".into()));
	}
}
