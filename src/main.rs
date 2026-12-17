use std::process::exit;

mod reading;
mod matrix;
mod generating;

fn validate_args(args: &Vec<String>) -> Result<(), String> {
	if args.len() < 2 || args.len() > 3 {
		return Err("Not enough arguments provided.".to_string());
	}
	Ok(())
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

fn generating(args: &Vec<String>) {
	let size = args[1].trim().parse()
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
	let matrix = generating::generate_matrix(size, pattern_str);
	matrix.draw();
}

fn reading(args: &Vec<String>) {
	let matrix = reading::parse_file_to_matrix(args);
	matrix.draw();
}

fn main() {
	let args: Vec<String> = std::env::args().collect();

	match validate_args(&args) {
		Ok(_) => {
			if args.len() == 2 {
				reading(&args);
			} else {
				generating(&args);
			}
		}
		Err(_) => usage(84),
	}
}
