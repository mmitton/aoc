use std::{collections::VecDeque, str::FromStr};

#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Number(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Bksp,
}

impl Button {
    fn calc(&self, num: usize) -> usize {
        let mut new_num = match self {
            Self::Number(n) => {
                let mag = n.ilog10();
                (num * 10_usize.pow(mag + 1)) + n
            }
            Self::Mul(n) => num * n,
            Self::Div(n) => num / n,
            Self::Replace(a, b) => {
                if num == 0 {
                    if *a == 0 {
                        return *b;
                    } else {
                        return 0;
                    }
                }
                let mut chars: Vec<char> = Vec::new();
                let mut num = num;
                while num > 0 {
                    let d = num % 10;
                    if d == *a {
                        chars.push(('0' as u8 + *b as u8) as char);
                    } else {
                        chars.push(('0' as u8 + d as u8) as char);
                    }
                    num /= 10;
                }
                chars
                    .iter()
                    .rev()
                    .collect::<String>()
                    .parse::<usize>()
                    .expect("what?")
            }
            Self::Octal => format!("{num:o}").parse().expect("what"),
            Self::Bksp => num / 10,
        };

        if new_num > 9999 {
            new_num = num;
        }
        return new_num;
    }
}

impl FromStr for Button {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let v = value
            .strip_prefix('[')
            .ok_or(Error::InvalidInput(value.into()))?;
        let v = v
            .strip_suffix(']')
            .ok_or(Error::InvalidInput(value.into()))?;

        if v == "bksp" {
            return Ok(Button::Bksp);
        }
        if v == "oct" {
            return Ok(Button::Octal);
        }
        if let Some(v) = v.strip_prefix("*") {
            return Ok(Button::Mul(v.parse()?));
        }
        if let Some(v) = v.strip_prefix("/") {
            return Ok(Button::Div(v.parse()?));
        }
        if let Some((a, b)) = v.split_once("->") {
            return Ok(Button::Replace(a.parse()?, b.parse()?));
        }

        Ok(Button::Number(v.parse()?))
    }
}

#[derive(Default)]
pub struct Day05 {
    buttons: Vec<Button>,
}

impl Day05 {
    pub fn new() -> Self {
        Self::default()
    }

    fn run(&self, max: usize) -> usize {
        let mut work: VecDeque<(usize, usize)> = VecDeque::new();
        let mut seen = HashSet::default();
        work.push_back((0, 1));
        seen.insert(0);

        while let Some((num, level)) = work.pop_front() {
            for b in self.buttons.iter() {
                let new_num = b.calc(num);
                if new_num == num {
                    continue;
                }

                if !seen.insert(new_num) {
                    continue;
                }
                if level != max {
                    work.push_back((new_num, level + 1));
                }
            }
        }

        seen.iter().sum()
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self.run(3).into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self.run(usize::MAX).into())
    }
}

impl helper::Runner for Day05 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        assert_eq!(lines.len(), 1);

        for b in lines[0].split(" ") {
            self.buttons.push(b.parse()?);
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
