use std::cmp::min;

use crate::matrix::{BestSquare, Matrix};

pub fn update_best_square(best_square: &mut BestSquare, size: usize, row: usize, col: usize) {
	if size > best_square.size {
		best_square.x = col + 1 - size;
		best_square.y = row + 1 - size;
		best_square.size = size;
	}
}

pub fn find_best_square(matrix: &Matrix) -> BestSquare {
	let mut best_square = BestSquare { size: 0, x: 0, y: 0 };
	let mut map = vec![vec![0; matrix.cols]; matrix.rows];

	for row in 0..matrix.rows {
		for col in 0..matrix.cols {
			if matrix.data[row][col] == 'o' {
				continue;
			}
			if row == 0 || col == 0 {
				map[row][col] = 1;
				update_best_square(&mut best_square, 1, row, col);
				continue;
			}

			let left = map[row][col - 1];
			let top = map[row - 1][col];
			let top_left = map[row - 1][col - 1];
			let new_size = 1 + min(min(left, top), top_left);
			map[row][col] = new_size;
			update_best_square(&mut best_square, new_size, row, col);
		}
	}

	best_square
}
