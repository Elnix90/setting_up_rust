pub struct Matrix {
	pub rows: i32,
	pub cols: i32,
	pub data: Vec<Vec<char>>,
}

impl Matrix {
	
	pub fn draw(&self) {
		for row in &self.data {
			for char in row {
				print!("{}", char);
			}
			println!();
		}
	}
}
