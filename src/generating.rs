use crate::matrix::Matrix;

pub fn generate_matrix(size: usize, pattern: &str) -> Matrix {
	let pattern_size = pattern.len();

	let mut data: Vec<Vec<char>> = Vec::new();
	let pattern_chars: Vec<char> = pattern.chars().collect();

	for row in 0..size {
		let mut current_row: Vec<char> = Vec::new();
		
		for col in 0..size {
			let index = (row * size + col) % pattern_size;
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