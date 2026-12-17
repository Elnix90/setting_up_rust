use crate::matrix::Matrix;

pub fn generate_matrix(size: i32, pattern: &str) -> Matrix {
	let pattern_size = pattern.len() as i32;

	let mut data: Vec<Vec<char>> = Vec::new();
	let pattern_chars: Vec<char> = pattern.chars().collect();

	for row in 0..size {
		let mut current_row: Vec<char> = Vec::new();
		
		for col in 0..size {
			let index = ((row * size + col) % pattern_size) as usize;
			current_row.push(pattern_chars[index]);
		}
		data.push(current_row);
	}

	Matrix {
		cols: size,
		rows: size,
		data,
	}
}