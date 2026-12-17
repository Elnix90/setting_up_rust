use crate::matrix::Matrix;
use std::{fs, process::exit};

pub fn parse_file_to_matrix(args: &Vec<String>) -> Matrix {
	let str = match fs::read_to_string(args[1].as_str()) {
		Ok(str) => str,
		Err(_) => exit(84),
	};

	let lines: Vec<&str> = str
		.lines()
		.skip(1)
		.collect();

	Matrix {
		rows: lines.len() as i32,
		cols: lines[0].len() as i32,
		data: lines
			.iter()
			.map(|line| {
				line.chars()
					.collect()
			})
			.collect(),
	}
}
