#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day03 {
    grid: Vec<Vec<bool>>,
    // grid_lens: HashMap<(usize, usize), HashMap<usize, Vec<(usize, usize)>>>,
}

impl Day03 {
    pub fn new() -> Self {
        Self::default()
    }

    fn get_squares_at(&self, x: usize, y: usize) -> usize {
        if !self.grid[y][x] {
            return 0;
        }
        let size = self.grid.len();
        let max_x_size = size - x;
        let max_y_size = size - y;
        let max_size = max_x_size.min(max_y_size);
        let mut total = 0;

        for size in 1..max_size {
            if self.grid[y + size][x] && self.grid[y + size][x + size] && self.grid[y][x + size] {
                total += 1;
            }
        }

        total
    }

    fn get_rotated_squares_at(&self, x0: usize, y0: usize) -> usize {
        if !self.grid[y0][x0] {
            return 0;
        }
        let size = self.grid.len();

        let mut total = 0;

        for y1 in y0..size {
            for x1 in x0 + 1..size {
                if x0 == x1 && y0 == y1 {
                    continue;
                }
                if !self.grid[y1][x1] {
                    continue;
                }

                let x2 = x0 as isize - (y1 - y0) as isize;
                let y2 = y0 + (x1 - x0);
                if x2 < 0 || y2 >= size {
                    continue;
                }
                let x2 = x2 as usize;
                if !self.grid[y2][x2] {
                    continue;
                }

                let x3 = x2 + (x1 - x0);
                let y3 = y2 + (y1 - y0);
                if x3 > size || y3 >= size {
                    continue;
                }
                if !self.grid[y3][x3] {
                    continue;
                }

                total += 1;
            }
        }

        total
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let size = self.grid.len();
        let mut total = 0;
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                total += self.get_squares_at(x, y);
            }
        }
        Ok(total.into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let size = self.grid.len();
        let mut total = 0;
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                total += self.get_rotated_squares_at(x, y);
            }
        }

        Ok(total.into())
    }
}

impl helper::Runner for Day03 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        for line in lines.iter() {
            let row: Vec<bool> = line.chars().map(|c| c == '#').collect();
            assert_eq!(row.len(), lines.len());
            self.grid.push(row);
        }
        Ok(())
    }

    fn run_part(&mut self, part: u8) -> Result<helper::RunOutput, Error> {
        match part {
            1 => self.part1(),
            2 => self.part2(),
            _ => Err(Error::Skipped),
        }
    }
}
