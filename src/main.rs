use std::process::exit;

mod reading;
mod matrix;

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


fn generating() {
	println!("Generating mode");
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
				generating();
			}
		}
		Err(_) => usage(84),
	}
}
