#![allow(clippy::needless_return)]

use adventofcode2022::*;
use std::time::Instant;

fn main() {
	let all = [[day01::part_one, day01::part_two]];
	let start = Instant::now();
	for (day, [one, two]) in all.iter().enumerate() {
		let input = common::get_input(day + 1);
		println!("Day {}:", day + 1);
		let start_one = Instant::now();
		let sol_one = one(&input);
		let dur_one = start_one.elapsed();
		println!("\t1: {:?} ({:?})", sol_one, dur_one);
		let start_two = Instant::now();
		let sol_two = two(&input);
		let dur_two = start_two.elapsed();
		println!("\t2: {:?} ({:?})", sol_two, dur_two);
	}
	println!("Total time: {:?}", start.elapsed());
}
