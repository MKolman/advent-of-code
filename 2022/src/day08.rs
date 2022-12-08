use wasm_bindgen::prelude::*;
fn parse_input(input: &str) -> Vec<Vec<i32>> {
	input
		.lines()
		.map(|l| l.trim().bytes().map(|c| c as i32 - ('0' as i32)).collect())
		.collect()
}

fn find_scenic_score(forest: &[Vec<i32>], i: usize, j: usize) -> usize {
	let h = forest[i][j];
	let mut cnt = 0;
	let mut result = 1;
	for v in forest[i].iter().skip(j + 1) {
		cnt += (*v <= h) as usize;
		if *v >= h {
			break;
		}
	}
	result *= cnt;
	cnt = 0;
	for v in forest[i].iter().take(j).rev() {
		cnt += (*v <= h) as usize;
		if *v >= h {
			break;
		}
	}
	result *= cnt;
	cnt = 0;
	for l in forest.iter().skip(i + 1) {
		cnt += (l[j] <= h) as usize;
		if l[j] >= h {
			break;
		}
	}
	result *= cnt;
	cnt = 0;
	for l in forest.iter().take(i).rev() {
		cnt += (l[j] <= h) as usize;
		if l[j] >= h {
			break;
		}
	}
	result *= cnt;

	result
}

#[wasm_bindgen(js_name = day08_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let forest = parse_input(input);
	let mut visible: Vec<Vec<bool>> = forest
		.iter()
		.map(|l| l.iter().map(|_| false).collect())
		.collect();

	for (i, l) in forest.iter().enumerate() {
		let mut h = -1;
		for (j, v) in l.iter().enumerate() {
			if *v > h {
				visible[i][j] = true;
				h = *v;
			}
		}

		h = -1;
		for (j, v) in l.iter().enumerate().rev() {
			if *v > h {
				visible[i][j] = true;
				h = *v;
			}
		}
	}
	for j in 0..forest[0].len() {
		let mut h = -1;
		for (i, l) in forest.iter().enumerate() {
			let v = l[j];
			if v > h {
				visible[i][j] = true;
				h = v;
			}
		}

		h = -1;
		for (i, l) in forest.iter().enumerate().rev() {
			let v = l[j];
			if v > h {
				visible[i][j] = true;
				h = v;
			}
		}
	}

	Ok(visible
		.iter()
		.map(|l| l.iter().filter(|&v| *v).count())
		.sum::<usize>()
		.to_string())
}

#[wasm_bindgen(js_name = day08_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let forest = parse_input(input);
	let scene: Vec<Vec<usize>> = (0..forest.len())
		.map(|i| {
			(0..forest[0].len())
				.map(|j| find_scenic_score(&forest, i, j))
				.collect()
		})
		.collect();
	Ok(scene
		.iter()
		.map(|l| l.iter().max().unwrap())
		.max()
		.unwrap()
		.to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(8);
		assert_eq!(part_one(&input), Ok("1782".into()));
		assert_eq!(part_two(&input), Ok("474606".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(8);
		assert_eq!(part_one(&input), Ok("21".into()));
		assert_eq!(part_two(&input), Ok("4".into()));
	}
}
