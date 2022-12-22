use wasm_bindgen::prelude::*;

// Please forgive me. I swear this is not my usual coding style (o.O) ¯\_(ツ)_/¯

#[derive(Debug)]
enum Move {
	Walk(usize),
	TurnLeft,
	TurnRight,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
	Part1,
	Part2Sample,
	Part2,
}

type Map = Vec<Vec<char>>;
fn parse(input: &str) -> Result<(Map, Vec<Move>), String> {
	let mut lines = input.lines();
	let mut result: Vec<Vec<char>> = Vec::new();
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

fn col_bounds(grid: &Map, col: usize) -> (usize, usize) {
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

fn row_bounds(grid: &Map, row: usize) -> (usize, usize) {
	let first = grid[row].iter().position(|c| c != &' ').unwrap();
	let last = grid[row].len() - 1;
	(first, last)
}

fn step_right(grid: &Map, row: usize, col: usize, mode: Mode) -> (usize, usize, usize) {
	match col + 1 < grid[row].len() {
		true if grid[row][col + 1] == '#' => (row, col, 0),
		true if grid[row][col + 1] == '.' => (row, col + 1, 0),
		_ => {
			if mode == Mode::Part2 {
				let ((nrow, ncol), dir) = warp_right(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 0);
				}
				(nrow, ncol, dir)
			} else if mode == Mode::Part2Sample {
				let ((nrow, ncol), dir) = warp_right_sample(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 0);
				}
				(nrow, ncol, dir)
			} else {
				let first_c = row_bounds(grid, row).0;
				if grid[row][first_c] == '#' {
					return (row, col, 0);
				}
				(row, first_c, 0)
			}
		}
	}
}

fn step_left(grid: &Map, row: usize, col: usize, mode: Mode) -> (usize, usize, usize) {
	match col {
		c if c == 0 || grid[row][c - 1] == ' ' => {
			if mode == Mode::Part2 {
				let ((nrow, ncol), dir) = warp_left(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 2);
				}
				(nrow, ncol, dir)
			} else if mode == Mode::Part2Sample {
				let ((nrow, ncol), dir) = warp_left_sample(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 2);
				}

				(nrow, ncol, dir)
			} else {
				let last_c = row_bounds(grid, row).1;
				if grid[row][last_c] == '#' {
					return (row, col, 2);
				}
				return (row, last_c, 2);
			}
		}
		c if grid[row][c - 1] == '#' => (row, col, 2),
		c => (row, c - 1, 2),
	}
}

fn step_down(grid: &Map, row: usize, col: usize, mode: Mode) -> (usize, usize, usize) {
	let is_next_row_ok =
		row + 1 < grid.len() && col < grid[row + 1].len() && grid[row + 1][col] != ' ';
	match is_next_row_ok {
		false => {
			if mode == Mode::Part2 {
				let ((nrow, ncol), dir) = warp_down(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 1);
				}
				(nrow, ncol, dir)
			} else if mode == Mode::Part2Sample {
				let ((nrow, ncol), dir) = warp_down_sample(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 1);
				}
				(nrow, ncol, dir)
			} else {
				let first_r = col_bounds(grid, col).0;
				if grid[first_r][col] == '#' {
					return (row, col, 1);
				}
				return (first_r, col, 1);
			}
		}
		true if grid[row + 1][col] == '#' => (row, col, 1),
		true => (row + 1, col, 1),
	}
}

fn step_up(grid: &Map, row: usize, col: usize, mode: Mode) -> (usize, usize, usize) {
	let is_prev_row_ok = row > 0 && col < grid[row - 1].len() && grid[row - 1][col] != ' ';
	match is_prev_row_ok {
		false => {
			if mode == Mode::Part2 {
				let ((nrow, ncol), dir) = warp_up(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 3);
				}
				(nrow, ncol, dir)
			} else if mode == Mode::Part2Sample {
				let ((nrow, ncol), dir) = warp_up_sample(grid, row, col);
				if grid[nrow][ncol] == '#' {
					return (row, col, 3);
				}
				(nrow, ncol, dir)
			} else {
				let last_r = col_bounds(grid, col).1;
				if grid[last_r][col] == '#' {
					return (row, col, 3);
				}
				return (last_r, col, 3);
			}
		}
		true if grid[row - 1][col] == '#' => (row, col, 3),
		true => (row - 1, col, 3),
	}
}

fn walk(
	grid: &Map,
	n_moves: usize,
	mut facing: usize,
	pos: (usize, usize),
	mode: Mode,
) -> (usize, usize, usize) {
	let (mut row, mut col) = pos;
	for _ in 0..n_moves {
		match facing {
			0 => (row, col, facing) = step_right(grid, row, col, mode),
			1 => (row, col, facing) = step_down(grid, row, col, mode),
			2 => (row, col, facing) = step_left(grid, row, col, mode),
			3 => (row, col, facing) = step_up(grid, row, col, mode),
			_ => {}
		}
	}
	(row, col, facing)
}

fn follow_path(grid: &Map, moves: &Vec<Move>, mode: Mode) -> ((usize, usize), usize) {
	let mut facing = 0;
	let mut pos = (0, grid[0].iter().position(|c| c == &'.').unwrap());
	for m in moves {
		match m {
			Move::TurnRight => facing = (facing + 1) % 4,
			Move::TurnLeft => facing = (facing + 3) % 4,
			Move::Walk(n) => (pos.0, pos.1, facing) = walk(grid, *n, facing, pos, mode),
		}
	}
	return (pos, facing);
}

fn warp_up_sample(grid: &Map, _: usize, col: usize) -> ((usize, usize), usize) {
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
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	}
}

fn warp_down_sample(grid: &Map, _: usize, col: usize) -> ((usize, usize), usize) {
	if col < 4 {
		return ((grid.len() - 1, 11 - col), 3);
	} else if col < 8 {
		let new_row = grid.len() - col + 3;
		let new_col = row_bounds(grid, new_row).0;
		return ((new_row, new_col), 0);
	} else if col < 12 {
		let new_col = 11 - col;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	} else {
		let new_row = col - 4;
		let new_col = row_bounds(grid, new_row).0;
		return ((new_row, new_col), 0);
	}
}

fn warp_right_sample(grid: &Map, row: usize, _: usize) -> ((usize, usize), usize) {
	if row < 4 {
		let new_row = grid.len() - 1 - row;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	} else if row < 8 {
		let new_col = 19 - row;
		let new_row = col_bounds(grid, new_col).0;
		return ((new_row, new_col), 1);
	} else {
		let new_row = grid.len() - 1 - row;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	}
}

fn warp_left_sample(grid: &Map, row: usize, _: usize) -> ((usize, usize), usize) {
	if row < 4 {
		let new_col = row + 4;
		let new_row = col_bounds(grid, new_col).0;
		return ((new_row, new_col), 1);
	} else if row < 8 {
		let new_col = 19 - row;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	} else {
		let new_col = 15 - row;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	}
}

fn warp_up(grid: &Map, _: usize, col: usize) -> ((usize, usize), usize) {
	if col < 50 {
		let new_row = 50 + col;
		let new_col = row_bounds(grid, new_row).0;
		return ((new_row, new_col), 0);
	} else if col < 100 {
		let new_row = col + 100;
		let new_col = row_bounds(grid, new_row).0;
		return ((new_row, new_col), 0);
	} else {
		let new_col = col - 100;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	}
}

fn warp_down(grid: &Map, _: usize, col: usize) -> ((usize, usize), usize) {
	if col < 50 {
		return ((0, col + 100), 1);
	} else if col < 100 {
		let new_row = col + 100;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	} else {
		let new_row = col - 50;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	}
}

fn warp_right(grid: &Map, row: usize, _: usize) -> ((usize, usize), usize) {
	if row < 50 {
		let new_row = 149 - row;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	} else if row < 100 {
		let new_col = row + 50;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	} else if row < 150 {
		let new_row = 149 - row;
		let new_col = row_bounds(grid, new_row).1;
		return ((new_row, new_col), 2);
	} else {
		let new_col = row - 100;
		let new_row = col_bounds(grid, new_col).1;
		return ((new_row, new_col), 3);
	}
}

fn warp_left(grid: &Map, row: usize, _: usize) -> ((usize, usize), usize) {
	if row < 50 {
		let new_row = 149 - row;
		return ((new_row, 0), 0);
	} else if row < 100 {
		let new_col = row - 50;
		let new_row = col_bounds(grid, new_col).0;
		return ((new_row, new_col), 1);
	} else if row < 150 {
		let new_row = 149 - row;
		return ((new_row, 50), 0);
	} else {
		let new_col = row - 100;
		let new_row = col_bounds(grid, new_col).0;
		return ((new_row, new_col), 1);
	}
}

fn _prn(grid: &Map, pos: (usize, usize), facing: usize) {
	println!();
	for (i, line) in grid
		.iter()
		.enumerate()
		.skip(0.max(pos.0 as i64 - 12) as usize)
		.take(25)
	{
		for (j, c) in line.iter().enumerate() {
			if (i, j) == pos {
				match facing {
					0 => print!(">"),
					1 => print!("v"),
					2 => print!("<"),
					3 => print!("^"),
					_ => print!("@"),
				}
			} else {
				print!("{}", c);
			}
		}
		println!();
	}
}

#[wasm_bindgen(js_name = day22_part_one)]
pub fn part_one(input: &str) -> Result<String, String> {
	let (grid, moves) = parse(input)?;
	let (pos, facing) = follow_path(&grid, &moves, Mode::Part1);
	Ok(((pos.0 + 1) * 1000 + (pos.1 + 1) * 4 + facing).to_string())
}

#[wasm_bindgen(js_name = day22_part_two)]
pub fn part_two(input: &str) -> Result<String, String> {
	let (grid, moves) = parse(input)?;
	let mode = if grid.len() < 100 {
		Mode::Part2Sample
	} else {
		Mode::Part2
	};
	let (pos, facing) = follow_path(&grid, &moves, mode);
	Ok(((pos.0 + 1) * 1000 + (pos.1 + 1) * 4 + facing).to_string())
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn test() {
		let input = crate::common::get_input(22);
		assert_eq!(part_one(&input), Ok("149250".into()));
		assert_eq!(part_two(&input), Ok("12462".into()));
	}

	#[test]
	fn test_sample() {
		let input = crate::common::get_sample_input(22);
		assert_eq!(part_one(&input), Ok("6032".into()));
		assert_eq!(part_two(&input), Ok("5031".into()));
	}
}
