#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day04 {
    barcodes: Vec<Vec<char>>,
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

impl Day04 {
    pub fn new() -> Self {
        Self::default()
    }

    fn check_unknowns(ans: &mut [char], barcode: &[char]) -> bool {
        // No need to actually find a solution, just find where a solution cannot exist

        let mut unknown = Vec::new();
        let mut tied_to: Vec<(usize, usize)> = Vec::new();

        for i in (0..ans.len()).rev() {
            let mut locks = HashSet::default();
            if ans[i] != '?' {
                locks.insert(ans[i]);
            }
            for j in (ans.len() + i..barcode.len()).step_by(ans.len()) {
                if barcode[j] != ans[i] && barcode[j] != '?' && ans[i] != '?' {
                    return false;
                }
                if barcode[j] != '?' {
                    locks.insert(barcode[j]);
                }
            }
            if locks.len() > 1 {
                return false;
            }
            if ans[i] == '?' {
                if let Some(t) = unknown
                    .iter()
                    .filter(|j| *j % ans.len() == i % ans.len())
                    .next()
                {
                    tied_to.push((i, *t));
                }
                unknown.push(i);
                ans[i] = COLORS[0];
            }
        }

        true
    }

    fn calc(barcode: &[char]) -> Vec<char> {
        let mut ans: Vec<char> = Vec::new();
        for i in 1..=barcode.len() {
            ans.clear();
            ans.extend(barcode.iter().take(i));
            if Self::check_unknowns(&mut ans, barcode) {
                return ans;
            }
        }
        panic!("No Answer");
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self
            .barcodes
            .iter()
            .map(|b| Self::calc(b).len())
            .sum::<usize>()
            .into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let mut full = Vec::new();
        for b in self.barcodes.iter() {
            full.extend(b.iter());
        }
        Ok(Self::calc(&full).len().into())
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
