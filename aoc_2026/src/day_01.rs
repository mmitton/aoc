#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Default)]
pub struct Day01 {
    ids: Vec<usize>,
}

impl Day01 {
    pub fn new() -> Self {
        Self::default()
    }

    fn get_counts(&self) -> Vec<(usize, usize)> {
        let mut counts: HashMap<usize, usize> = HashMap::default();
        for id in self.ids.iter() {
            *counts.entry(*id).or_default() += 1;
        }
        let mut counts: Vec<(usize, usize)> = counts.iter().map(|(k, v)| (*v, *k)).collect();
        counts.sort();
        counts
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let counts = self.get_counts();
        Ok(counts
            .iter()
            .rev()
            .take(3)
            .map(|(_, id)| *id)
            .product::<usize>()
            .into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let counts = self.get_counts();
        Ok(counts
            .iter()
            .take(3)
            .map(|(_, id)| *id)
            .product::<usize>()
            .into())
    }
}

impl helper::Runner for Day01 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        for line in lines.iter() {
            self.ids.push(line.parse()?);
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
