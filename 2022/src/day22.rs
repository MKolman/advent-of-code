use wasm_bindgen::prelude::*;

#[derive(Debug)]
enum Move {
	Walk(usize),
	TurnLeft,
	TurnRight,
}

fn parse(input: &str) -> Result<(Vec<Vec<char>>, Vec<Move>), String> {
	let mut result = Vec::new();
	let mut lines = input.lines();
	for l in &mut lines {
		if l.is_empty() {
			break;
		}
		result.push(l.chars().collect());
	}
	let Some(rules) = lines.next() else {return Err("Rules are missing".into())};
	let mut moves = Vec::new();
	let mut n = 0;
	for c in rules.chars() {
		match c {
			'L' => {
				moves.push(Move::Walk(n));
				n = 0;
				moves.push(Move::TurnLeft);
			}
			'R' => {
				moves.push(Move::Walk(n));
				n = 0;
				moves.push(Move::TurnRight);
			}
			'0'..='9' => {
				n *= 10;
				n += c as usize - '0' as usize;
			}
			_ => return Err(format!("Unknown rule {}", c)),
		}
	}
	moves.push(Move::Walk(n));
	Ok((result, moves))
}

fn col_bounds(grid: &[Vec<char>], col: usize) -> (usize, usize) {
	let first = grid
		.iter()
		.position(|r| r.len() > col && r[col] != ' ')
		.unwrap();
	let last = grid.len()
		- 1 - grid
		.iter()
		.rev()
		.position(|r| r.len() > col && r[col] != ' ')
		.unwrap();
	(first, last)
}

fn row_bounds(grid: &[Vec<char>], row: usize) -> (usize, usize) {
	let first = grid[row].iter().position(|c| c != &' ').unwrap();
	let last = grid[row].len() - 1;
	(first, last)
}

fn step_right(grid: &[Vec<char>], row: usize, col: usize) -> usize {
	match col + 1 < grid[row].len() {
		true if grid[row][col + 1] == '#' => col,
		true if grid[row][col + 1] == '.' => col + 1,
		_ => {
			let first_c = row_bounds(grid, row).0;
			if grid[row][first_c] == '#' {
				return col;
			}
			first_c
		}
	}
}

fn step_left(grid: &[Vec<char>], row: usize, col: usize) -> usize {
	match col {
		c if c == 0 || grid[row][c - 1] == ' ' => {
			let last_c = row_bounds(grid, row).1;
			if grid[row][last_c] == '#' {
				return col;
			}
			return last_c;
		}
		c if grid[row][c - 1] == '#' => col,
		c => c - 1,
	}
}

fn step_down(grid: &[Vec<char>], row: usize, col: usize) -> usize {
	let is_next_row_ok =
		row + 1 < grid.len() && col < grid[row + 1].len() && grid[row + 1][col] != ' ';
	match is_next_row_ok {
		false => {
			let first_r = col_bounds(grid, col).0;
			if grid[first_r][col] == '#' {
				return row;
			}
			return first_r;
		}
		true if grid[row + 1][col] == '#' => row,
		true => row + 1,
	}
}

fn step_up(grid: &[Vec<char>], row: usize, col: usize) -> usize {
	let is_prev_row_ok = row > 0 && col < grid[row - 1].len() && grid[row - 1][col] != ' ';
	match is_prev_row_ok {
		false => {
			let last_r = col_bounds(grid, col).1;
			if grid[last_r][col] == '#' {
				return row;
			}
			return last_r;
		}
		true if grid[row - 1][col] == '#' => row,
		true => row - 1,
	}
}

fn walk(grid: &[Vec<char>], n_moves: usize, facing: usize, pos: (usize, usize)) -> (usize, usize) {
	let (mut row, mut col) = pos;
	for _ in 0..n_moves {
		match facing {
			0 => col = step_right(grid, row, col),
			1 => row = step_down(grid, row, col),
			2 => col = step_left(grid, row, col),
			3 => row = step_up(grid, row, col),
			_ => {}
		}
	}
	(row, col)
}

fn follow_path(grid: &[Vec<char>], moves: &Vec<Move>) -> ((usize, usize), usize) {
	let mut facing = 0;
	let mut pos = (0, grid[0].iter().position(|c| c == &'.').unwrap());
	println!("Start at {:?}", pos);
	for m in moves {
		match m {
			Move::TurnRight => facing = (facing + 1) % 4,
			Move::TurnLeft => facing = (facing + 3) % 4,
			Move::Walk(n) => pos = walk(grid, *n, facing, pos),
		}
		println!("Moved to {:?} {} with {:?}", pos, facing, m);
	}
	return (pos, facing);
}

fn warp_up(grid: &[Vec<char>], row: usize, col: usize) -> ((usize, usize), usize) {
	if col < 4 {
		return ((0, 11 - col), 1);
	} else if col < 8 {
		let new_row = col - 4;
		let new_col = row_bounds(grid, new_row).0;
		return ((new_row, new_col), 0);
	} else if col < 12 {
		let new_col = 11 - col;
		let new_row = col_bounds(grid, new_col).0;
		return ((new_row, new_col), 1);
	} else {
		let new_row = 19 - col;
		let new_col = row_bounds(grid, row).1;
		return ((new_row, new_col), 2);
	}
}

#[wasm_bindgen(js_name = day22_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (grid, moves) = parse(input)?;
	// for l in &grid {
	// 	println!("{}", l.iter().cloned().collect::<String>());
	// }
	let (pos, facing) = follow_path(&grid, &moves);
	Ok(((pos.0 + 1) * 1000 + (pos.1 + 1) * 4 + facing).to_string())
}

#[wasm_bindgen(js_name = day22_part_two)]
pub fn part_two(_input: &str) -> Result<String, String> {
	Err("Unimplemented".into())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(22);
		assert_eq!(part_one(&input), Ok("149250".into()));
		assert_eq!(part_two(&input), Err("Unimplemented".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(22);
		assert_eq!(part_one(&input), Ok("6032".into()));
		assert_eq!(part_two(&input), Ok("5031".into()));
	}
}
