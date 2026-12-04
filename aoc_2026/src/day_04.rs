#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day04 {
    barcodes: Vec<Vec<char>>,
}

impl Day04 {
    pub fn new() -> Self {
        Self::default()
    }

    fn calc(barcode: &[char]) -> usize {
        let mut locks = HashSet::default();
        'scan: for k in 1..=barcode.len() {
            for i in 0..k {
                locks.clear();
                if barcode[i] != '?' {
                    locks.insert(barcode[i]);
                }
                for j in (k + i..barcode.len()).step_by(k) {
                    if barcode[j] != barcode[i] && barcode[j] != '?' && barcode[i] != '?' {
                        continue 'scan;
                    }
                    if barcode[j] != '?' {
                        locks.insert(barcode[j]);
                    }
                }
                if locks.len() > 1 {
                    continue 'scan;
                }
            }

            return k;
        }
        panic!("No Answer");
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self
            .barcodes
            .iter()
            .map(|b| Self::calc(b))
            .sum::<usize>()
            .into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let mut full = Vec::new();
        for b in self.barcodes.iter() {
            full.extend(b.iter());
        }
        Ok(Self::calc(&full).into())
    }
}

impl helper::Runner for Day04 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        for line in lines.iter() {
            self.barcodes.push(line.chars().collect());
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
