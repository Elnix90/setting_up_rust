use std::process::exit;

use crate::matrix::Matrix;

mod computing;
mod generating;
mod matrix;
mod reading;

fn validate_args(args: &Vec<String>) -> Result<(), String> {
	match args.len() {
		2 => return Ok(()),
		3 => {
			if args[1]
				.trim()
				.parse::<i32>()
				.is_err()
			{
				return Err("Invalid size provided.".to_string());
			}
			return validate_pattern(&args[2]);
		}
		_ => return Err("Invalid number of arguments.".to_string()),
	}
}

fn usage(return_code: i32) {
	println!("Usage: \n\t./setting_up <file>\n\t./setting_up <size> <pattern>");
	exit(return_code);
}

fn validate_pattern(pattern: &str) -> Result<(), String> {
	if pattern.is_empty() {
		return Err("Pattern cannot be empty.".to_string());
	}
	for c in pattern.chars() {
		if c != '.' && c != 'o' {
			return Err(format!("Pattern must contain only '.' or 'o' characters, found '{c}'").to_string());
		}
	}
	Ok(())
}

fn generating(args: &Vec<String>) -> Matrix {
	let size = args[1]
		.trim()
		.parse()
		.map_err(|_| "Invalid size provided.".to_string())
		.unwrap_or_else(|err| {
			println!("{err}");
			exit(84);
		});

	let pattern_str = args[2].as_str();
	validate_pattern(&pattern_str).unwrap_or_else(|err| {
		println!("{err}");
		exit(84);
	});
	generating::generate_matrix(size, pattern_str)
}

fn process(args: &Vec<String>) {
	let matrix = if args.len() == 2 { reading::parse_file_to_matrix(args) } else { generating(&args) };

	let best_square = computing::find_best_square(&matrix);
	matrix.draw_with_best_square(&best_square);
}

fn main() {
	let args: Vec<String> = std::env::args().collect();

	match validate_args(&args) {
		Ok(_) => process(&args),
		Err(_) => usage(84),
	}
}
