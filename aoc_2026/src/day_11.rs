use std::str::FromStr;

#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Debug, Copy, Clone)]
enum Condition {
    None,
    LessThan(isize),
    GreaterThan(isize),
}

impl FromStr for Condition {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((_, num)) = s.split_once(" < ") {
            Ok(Condition::LessThan(num.parse()?))
        } else if let Some((_, num)) = s.split_once(" > ") {
            Ok(Condition::GreaterThan(num.parse()?))
        } else {
            Err(Error::InvalidInput(format!("Not a condition: {s}")))
        }
    }
}

impl Condition {
    fn allow(&self, acc: isize) -> bool {
        match self {
            Self::None => true,
            Self::LessThan(num) => acc < *num,
            Self::GreaterThan(num) => acc > *num,
        }
    }

    fn split(&self, r: Range) -> (Option<Range>, Option<Range>) {
        match *self {
            Self::None => (Some(r), None),
            Self::LessThan(num) => {
                if r.hi < num {
                    (Some(r), None)
                } else if r.lo >= num {
                    (None, Some(r))
                } else {
                    (
                        Some(Range {
                            lo: r.lo,
                            hi: num - 1,
                        }),
                        Some(Range { lo: num, hi: r.hi }),
                    )
                }
            }
            Self::GreaterThan(num) => {
                if r.lo > num {
                    (Some(r), None)
                } else if r.hi <= num {
                    (None, Some(r))
                } else {
                    (
                        Some(Range {
                            lo: num + 1,
                            hi: r.hi,
                        }),
                        Some(Range { lo: r.lo, hi: num }),
                    )
                }
            }
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Op {
    Add(isize, Condition),
    Sub(isize, Condition),
}

impl FromStr for Op {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (op, cond) = if let Some((op, cond)) = s.split_once(" if ") {
            let cond: Condition = cond.parse()?;
            (op, cond)
        } else {
            (s, Condition::None)
        };

        let Some(op) = op.strip_prefix("acc = ") else {
            return Err(Error::InvalidInput(format!("Not an operation: {s}")));
        };

        if let Some(num) = op.strip_prefix("acc + ") {
            Ok(Op::Add(num.parse()?, cond))
        } else if let Some(num) = op.strip_suffix(" - acc") {
            Ok(Op::Sub(num.parse()?, cond))
        } else {
            Err(Error::InvalidInput(format!("Not an operation: {s}")))
        }
    }
}

impl Op {
    fn exec(&self, acc: isize) -> isize {
        match self {
            Self::Add(num, cond) => {
                if cond.allow(acc) {
                    acc + num
                } else {
                    acc
                }
            }
            Self::Sub(num, cond) => {
                if cond.allow(acc) {
                    num - acc
                } else {
                    acc
                }
            }
        }
    }

    fn exec_range_reverse(&self, y: Range, out: &mut Vec<Range>) {
        match *self {
            Self::Add(num, cond) => {
                // Branch 1: condition was true (y = x + num  =>  x = y - num)
                let cand = Range {
                    lo: y.lo - num,
                    hi: y.hi - num,
                };
                if let (Some(matched), _) = cond.split(cand) {
                    out.push(matched);
                }

                // Branch 2: condition was false (y = x)
                if let (_, Some(unmatched)) = cond.split(y) {
                    out.push(unmatched);
                }
            }
            Self::Sub(num, cond) => {
                // Branch 1: condition was true (y = num - x  =>  x = num - y)
                let cand = Range {
                    lo: num - y.hi,
                    hi: num - y.lo,
                };
                if let (Some(matched), _) = cond.split(cand) {
                    out.push(matched);
                }

                // Branch 2: condition was false (y = x)
                if let (_, Some(unmatched)) = cond.split(y) {
                    out.push(unmatched);
                }
            }
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    lo: isize,
    hi: isize,
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    if ranges.is_empty() {
        return ranges;
    }
    ranges.sort_unstable();

    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
    for r in ranges {
        if let Some(last) = merged.last_mut() {
            if r.lo <= last.hi.saturating_add(1) {
                last.hi = last.hi.max(r.hi);
                continue;
            }
        }
        merged.push(r);
    }
    merged
}

#[derive(Default)]
pub struct Day11 {
    ops: Vec<Op>,
}

impl Day11 {
    pub fn new() -> Self {
        Self::default()
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let mut acc = 2026;
        for op in self.ops.iter() {
            acc = op.exec(acc);
        }
        Ok(acc.into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let mut ranges = vec![Range { lo: 2026, hi: 2026 }];

        for op in self.ops.iter().rev() {
            let mut next = Vec::with_capacity(ranges.len() * 2);
            for r in ranges {
                op.exec_range_reverse(r, &mut next);
            }
            ranges = merge_ranges(next);
        }

        // Total count of starting values that end at 2026:
        let count: isize = ranges.iter().map(|r| r.hi - r.lo + 1).sum();
        Ok(count.into())
    }
}

impl helper::Runner for Day11 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;

        for line in lines.iter() {
            self.ops.push(line.parse()?);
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
