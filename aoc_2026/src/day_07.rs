#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Instruction {
    Delta(usize, isize, isize),
    Between(usize, usize),
}

#[derive(Debug, Clone)]
struct Location {
    location: Option<(Frac, Frac)>,
    instructions: Vec<Instruction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128,
}

impl Frac {
    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0);
        if num == 0 {
            return Self { num: 0, den: 1 };
        }
        let g = Self::gcd(num.abs(), den.abs());
        let sign = if den < 0 { -1 } else { 1 };
        Self {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn gcd(mut a: i128, mut b: i128) -> i128 {
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }
}

impl Add for Frac {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }
}

impl Sub for Frac {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

impl Mul for Frac {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.num, self.den * rhs.den)
    }
}

impl Div for Frac {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den, self.den * rhs.num)
    }
}

fn solve_locations(locations: &mut [Location]) {
    let n_vars = locations.len();
    let mut mat: Vec<Vec<Frac>> = Vec::new();
    let make_row = || vec![Frac::from_int(0); n_vars + 2];

    for (i, loc) in locations.iter().enumerate() {
        // Known coordinate: loc[i] = (x, y)
        if let Some((x, y)) = loc.location {
            let mut row = make_row();
            row[i] = Frac::from_int(1);
            row[n_vars] = x; // Frac::from_int(x as i128);
            row[n_vars + 1] = y; // Frac::from_int(y as i128);
            mat.push(row);
        }

        // Relative constraints on loc[i]
        for &inst in &loc.instructions {
            let mut row = make_row();
            match inst {
                // loc[i] - loc[other] = (dx, dy)
                Instruction::Delta(other, dx, dy) => {
                    row[i] = row[i] + Frac::from_int(1);
                    row[other] = row[other] - Frac::from_int(1);
                    row[n_vars] = Frac::from_int(dx as i128);
                    row[n_vars + 1] = Frac::from_int(dy as i128);
                }
                // 2*loc[i] - loc[a] - loc[b] = 0
                Instruction::Between(a, b) => {
                    row[i] = row[i] + Frac::from_int(2);
                    row[a] = row[a] - Frac::from_int(1);
                    row[b] = row[b] - Frac::from_int(1);
                }
            }
            mat.push(row);
        }
    }

    let n_rows = mat.len();
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    // Gauss-Jordan elimination to Reduced Row Echelon Form (RREF)
    for col in 0..n_vars {
        if pivot_row >= n_rows {
            break;
        }
        let Some(sel) = (pivot_row..n_rows).find(|&r| !mat[r][col].is_zero()) else {
            continue;
        };
        mat.swap(pivot_row, sel);

        let pivot_val = mat[pivot_row][col];
        for c in col..n_vars + 2 {
            mat[pivot_row][c] = mat[pivot_row][c] / pivot_val;
        }

        for r in 0..n_rows {
            if r != pivot_row && !mat[r][col].is_zero() {
                let factor = mat[r][col];
                for c in col..n_vars + 2 {
                    let sub = factor * mat[pivot_row][c];
                    mat[r][c] = mat[r][c] - sub;
                }
            }
        }

        pivot_cols.push((pivot_row, col));
        pivot_row += 1;
    }

    // Write uniquely solved coordinates back into locations
    for (r, pcol) in pivot_cols {
        let is_unique = (0..n_vars).all(|c| c == pcol || mat[r][c].is_zero());
        if is_unique {
            let x = mat[r][n_vars];
            let y = mat[r][n_vars + 1];
            locations[pcol].location = Some((x, y));
        }
    }
}

#[derive(Default)]
pub struct Day07 {
    names: HashMap<String, usize>,
    locations: Vec<Location>,
}

impl Day07 {
    pub fn new() -> Self {
        Self::default()
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        solve_locations(&mut self.locations);
        let id = self.find_name("SHOVEL");
        let (x, y) = self.locations[id].location.ok_or(Error::Unsolved)?;
        if x.den == 1 && y.den == 1 {
            Ok(format!("{x},{y}", x = x.num, y = y.num).into())
        } else {
            Err(Error::Unsolved)
        }
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        solve_locations(&mut self.locations);
        let id = self.find_name("X");
        let (x, y) = self.locations[id].location.ok_or(Error::Unsolved)?;
        if x.den == 1 && y.den == 1 {
            Ok(format!("{x},{y}", x = x.num, y = y.num).into())
        } else {
            Err(Error::Unsolved)
        }
    }

    fn find_name(&mut self, name: &str) -> usize {
        let next_id = self.names.len();
        let name_id = *self.names.entry(name.into()).or_insert(next_id);
        if name_id == next_id {
            self.locations.push(Location {
                location: None,
                instructions: Vec::new(),
            });
        }
        name_id
    }
}

impl helper::Runner for Day07 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        for line in lines.iter() {
            let (name, rest) = line
                .split_once(" is ")
                .ok_or(Error::InvalidInput(line.into()))?;
            let name_id = self.find_name(name);
            if let Some(rest) = rest.strip_prefix("at ") {
                let (x, y) = rest
                    .split_once(",")
                    .ok_or(Error::InvalidInput(line.into()))?;
                let x: isize = x.parse()?;
                let y: isize = y.parse()?;
                self.locations[name_id].location =
                    Some((Frac::from_int(x as i128), Frac::from_int(y as i128)));
            } else if let Some(rest) = rest.strip_prefix("between ") {
                let (a, b) = rest
                    .split_once(" and ")
                    .ok_or(Error::InvalidInput(line.into()))?;
                let a = self.find_name(a);
                let b = self.find_name(b);
                let (a, b) = if a < b { (a, b) } else { (b, a) };
                self.locations[name_id]
                    .instructions
                    .push(Instruction::Between(a, b));
            } else if let Some((rest, from)) = rest.split_once(" from ") {
                let from = self.find_name(from);
                let (x, y) = rest
                    .split_once(",")
                    .ok_or(Error::InvalidInput(line.into()))?;
                let x: isize = x.parse()?;
                let y: isize = y.parse()?;
                self.locations[name_id]
                    .instructions
                    .push(Instruction::Delta(from, x, y));
            } else {
                return Err(Error::InvalidInput(line.into()));
            }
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
