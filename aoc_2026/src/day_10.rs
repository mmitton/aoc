#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct GroupState {
    robots: [(i8, i8); 12],
    len: u8,
}

impl GroupState {
    fn from_positions(positions: &[(usize, usize)]) -> Self {
        let mut robots = [(0i8, 0i8); 12];
        for (i, &(x, y)) in positions.iter().enumerate() {
            robots[i] = (x as i8, y as i8);
        }
        let mut state = Self {
            robots,
            len: positions.len() as u8,
        };
        state.canonicalize();
        state
    }

    fn canonicalize(&mut self) {
        let len = self.len as usize;
        self.robots[..len].sort_unstable();
        let mut write = 0;
        for read in 0..len {
            if write == 0 || self.robots[read] != self.robots[write - 1] {
                self.robots[write] = self.robots[read];
                write += 1;
            }
        }
        for slot in &mut self.robots[write..len] {
            *slot = (0, 0);
        }
        self.len = write as u8;
    }
}

#[derive(Default)]
struct Region {
    map: Vec<Vec<char>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

impl Region {
    fn find_shelter(&self, sx: usize, sy: usize) -> usize {
        let mut work = VecDeque::new();
        let mut seen = HashSet::default();
        work.push_back((sx, sy, 0));
        seen.insert((sx, sy));

        while let Some((x, y, d)) = work.pop_front() {
            for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if self.map[y][x] == '#' {
                    continue;
                }
                if self.map[y][x] == 'S' {
                    return d + 1;
                }
                if seen.insert((x, y)) {
                    work.push_back((x, y, d + 1));
                }
            }
        }
        panic!("No Solution from {sx},{sy}");
    }

    fn find_individual_paths(&self) -> Vec<usize> {
        self.robots
            .iter()
            .copied()
            .map(|(x, y)| self.find_shelter(x, y))
            .collect()
    }

    fn compute_shelter_distances(&self) -> Vec<Vec<usize>> {
        let height = self.map.len();
        let width = self.map[0].len();
        let mut dist = vec![vec![usize::MAX; width]; height];
        let mut work = VecDeque::new();

        for &(sx, sy) in &self.shelters {
            dist[sy][sx] = 0;
            work.push_back((sx, sy));
        }

        while let Some((x, y)) = work.pop_front() {
            let next_d = dist[y][x] + 1;
            for (dx, dy) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)] {
                let nx = x.wrapping_add_signed(dx);
                let ny = y.wrapping_add_signed(dy);
                if ny < height && nx < width && self.map[ny][nx] != '#' && next_d < dist[ny][nx] {
                    dist[ny][nx] = next_d;
                    work.push_back((nx, ny));
                }
            }
        }

        dist
    }

    fn heuristic(state: &GroupState, dist: &[Vec<usize>]) -> usize {
        state.robots[..state.len as usize]
            .iter()
            .map(|&(x, y)| dist[y as usize][x as usize])
            .max()
            .unwrap_or(0)
    }

    fn find_group_path(&self) -> usize {
        let dist = self.compute_shelter_distances();
        let start = GroupState::from_positions(&self.robots);
        let start_h = Self::heuristic(&start, &dist);
        assert!(
            start_h != usize::MAX,
            "At least one robot cannot reach any shelter"
        );

        let mut open = BinaryHeap::new();
        let mut best_g = HashMap::default();

        best_g.insert(start, 0usize);
        open.push(Reverse((start_h, start_h, start)));

        while let Some(Reverse((f, h, state))) = open.pop() {
            let g = f - h;
            if h == 0 {
                return g;
            }
            if g > best_g[&state] {
                continue;
            }

            let next_g = g + 1;
            for (dx, dy) in [(0i8, -1i8), (0, 1), (-1, 0), (1, 0)] {
                let mut next = state;
                for (x, y) in next.robots[..next.len as usize].iter_mut() {
                    let nx = (*x + dx) as usize;
                    let ny = (*y + dy) as usize;
                    if self.map[ny][nx] != '#' {
                        *x += dx;
                        *y += dy;
                    }
                }
                next.canonicalize();

                let prev_best = best_g.get(&next).copied().unwrap_or(usize::MAX);
                if next_g < prev_best {
                    best_g.insert(next, next_g);
                    let next_h = Self::heuristic(&next, &dist);
                    open.push(Reverse((next_g + next_h, next_h, next)));
                }
            }
        }

        panic!("No Solution for group path");
    }
}

#[derive(Default)]
pub struct Day10 {
    regions: Vec<Region>,
}

impl Day10 {
    pub fn new() -> Self {
        Self::default()
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self
            .regions
            .iter()
            .map(|r| r.find_individual_paths().iter().sum::<usize>())
            .product::<usize>()
            .into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        Ok(self
            .regions
            .iter()
            .map(|r| r.find_group_path())
            .product::<usize>()
            .into())
    }
}

impl helper::Runner for Day10 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        let mut region = Region::default();
        for line in lines.iter() {
            if line.is_empty() {
                self.regions.push(region);
                region = Region::default();
            } else {
                let mut row = Vec::new();
                for (x, c) in line.chars().enumerate() {
                    if c == '@' {
                        region.robots.push((x, region.map.len()));
                        row.push('.');
                    } else if c == 'S' {
                        region.shelters.push((x, region.map.len()));
                        row.push('S');
                    } else {
                        row.push(c);
                    }
                }
                region.map.push(row);
            }
        }

        if !region.map.is_empty() {
            self.regions.push(region);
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
