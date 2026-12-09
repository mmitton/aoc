#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day08 {
    seed: Vec<char>,
    start: usize,
    len: usize,
}

#[derive(Default)]
struct Triangle {
    levels: Vec<usize>,
}

impl Triangle {
    fn calc_levels(&mut self, top: usize) {
        if self.levels.is_empty() {
            self.levels.push(0);
        }

        loop {
            let at = *self.levels.last().unwrap();
            if at > top {
                break;
            }

            self.levels.push(at + self.levels.len());
        }
    }

    fn seed_index(&mut self, i: usize, seed_len: usize) -> usize {
        if i < seed_len {
            return i;
        }
        let mut i = i - seed_len;
        self.calc_levels(i);
        let mut last_level = self.levels.len() - 1;

        loop {
            let level = match self.levels[0..=last_level].binary_search(&i) {
                Ok(idx) => idx,
                Err(idx) => idx - 1,
            };

            let level_start = self.levels[level];
            let level_offset = i - level_start;
            let seed_index = level + level - level_offset;

            if seed_index < seed_len {
                return seed_index;
            }
            i = seed_index - seed_len;
            last_level = level;
        }
    }
}

impl Day08 {
    pub fn new() -> Self {
        Self::default()
    }

    /*
    fn get_password(&self, start: usize, len: usize) -> String {
        fn resolve(mut p: usize, seed_len: usize) -> usize {
            while p >= seed_len {
                let q = p - seed_len;
                // Block k (length k) starts at offset k(k-1)/2 past the seed.
                let mut k = (2.0 * q as f64).sqrt() as usize + 1;
                while k * (k - 1) / 2 > q {
                    k -= 1;
                }
                while k * (k + 1) / 2 <= q {
                    k += 1;
                }
                let i = q - k * (k - 1) / 2;
                // Block k is chars[k-1..2k-1] reversed.
                p = 2 * k - 2 - i;
            }
            p
        }
        (start..start + len)
            .map(|i| self.seed[resolve(i, self.seed.len())])
            .collect()
    }
    */

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let mut password = String::new();
        let mut triangle = Triangle::default();
        for i in self.start..self.start + self.len {
            let idx = triangle.seed_index(i, self.seed.len());
            password.push(self.seed[idx]);
        }
        Ok(password.into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let mut password = String::new();
        let mut triangle = Triangle::default();
        self.start += 100000000000000;
        for i in self.start..self.start + self.len {
            let idx = triangle.seed_index(i, self.seed.len());
            password.push(self.seed[idx]);
        }
        Ok(password.into())
    }
}

impl helper::Runner for Day08 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        assert_eq!(lines.len(), 3);
        match (
            lines[0].strip_prefix("Seed: "),
            lines[1].strip_prefix("Password start: "),
            lines[2].strip_prefix("Password length: "),
        ) {
            (Some(seed), Some(start), Some(len)) => {
                self.seed.extend(seed.chars());
                self.start = start.parse::<usize>()? - 1;
                self.len = len.parse()?;
            }
            _ => return Err(Error::InvalidInput(lines.join("\n"))),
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
