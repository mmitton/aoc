#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day03 {
    grid: Vec<Vec<bool>>,
    grid_lens: HashMap<(usize, usize), HashMap<usize, Vec<(usize, usize)>>>,
}

impl Day03 {
    pub fn new() -> Self {
        Self::default()
    }

    fn get_squares_at_1(&self, x: usize, y: usize) -> usize {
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

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let size = self.grid.len();
        let mut total = 0;
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                total += self.get_squares_at_1(x, y);
            }
        }
        Ok(total.into())
    }

    fn find_grid_lens_size(&self, pos: &(usize, usize), size: usize) -> Vec<(usize, usize)> {
        match self.grid_lens.get(pos) {
            Some(lens) => match lens.get(&size) {
                Some(cells) => cells.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        fn dist(p1: (usize, usize), p2: (usize, usize)) -> usize {
            let x_dist = (p1.0 as isize) - (p2.0 as isize);
            let y_dist = (p1.1 as isize) - (p2.1 as isize);
            ((x_dist * x_dist) + (y_dist * y_dist)) as usize
        }
        let size = self.grid.len();
        for y in 0..size {
            for x in 0..size {
                if !self.grid[y][x] {
                    continue;
                }
                for y1 in y..size {
                    for x1 in 0..size {
                        if y1 == y && x1 <= x {
                            continue;
                        }
                        if !self.grid[y1][x1] {
                            continue;
                        }
                        let dist = dist((x, y), (x1, y1));
                        self.grid_lens
                            .entry((x, y))
                            .or_default()
                            .entry(dist as usize)
                            .or_default()
                            .push((x1, y1));
                    }
                }
            }
        }

        let mut total = 0;
        for y in 0..size {
            for x in 0..size {
                if let Some(lens) = self.grid_lens.get(&(x, y)) {
                    for (cur_size, cells) in lens.iter() {
                        for (i, c1) in cells.iter().enumerate() {
                            'scan: for c2 in cells.iter().skip(i + 1) {
                                let p1_cells = self.find_grid_lens_size(c1, *cur_size);
                                let p2_cells = self.find_grid_lens_size(c2, *cur_size);
                                let c1_c2_dist = dist(*c1, *c2);

                                for c in p1_cells.iter() {
                                    if p2_cells.contains(c) && dist((x, y), *c) == c1_c2_dist {
                                        total += 1;
                                        continue 'scan;
                                    }
                                }
                            }
                        }
                        if cells.len() == 2 {}
                    }
                }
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
