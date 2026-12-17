pub struct Matrix {
	pub rows: usize,
	pub cols: usize,
	pub data: Vec<Vec<char>>,
}

pub struct BestSquare {
	pub size: usize,
	pub x: usize,
	pub y: usize,
}

impl Matrix {
	
	// pub fn draw(&self) {
	// 	for row in &self.data {
	// 		for char in row {
	// 			print!("{}", char);
	// 		}
	// 		println!();
	// 	}
	// }

	pub fn draw_with_best_square(&self, best_square: &BestSquare) {		
		for row in 0..self.rows {
			for col in 0..self.cols {
				if row >= best_square.y
					&& row < best_square.y + best_square.size
					&& col >= best_square.x
					&& col < best_square.x + best_square.size
				{
					print!("x");
				} else {
					print!("{}", self.data[row as usize][col as usize]);
				}
			}
			println!();
		}
	}
}
