#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Debug, Default, Clone)]
struct Light {
    connected_to: Vec<usize>,
    at: Option<(isize, isize)>,
}

#[derive(Default)]
pub struct Day06 {
    size: isize,
    lights: Vec<Light>,
    light_map: HashMap<(isize, isize), usize>,
}

impl Day06 {
    pub fn new() -> Self {
        Self::default()
    }

    fn set_light_at(&mut self, idx: usize, at: (isize, isize)) {
        assert!(self.lights[idx].at.is_none());
        self.lights[idx].at = Some(at);
        self.light_map.insert(at, idx);
    }

    fn last_unmapped(&self, idx: usize) -> Option<usize> {
        let mut last = None;
        for i in self.lights[idx].connected_to.iter().copied() {
            if self.lights[i].at.is_none() {
                if last.is_some() {
                    return None;
                }
                last = Some(i);
            }
        }

        last
    }

    fn place_lights(&mut self, orient: usize) -> usize {
        self.light_map.clear();
        for l in self.lights.iter_mut() {
            l.at = None;
        }

        let corners = self
            .lights
            .iter()
            .enumerate()
            .filter_map(|(i, l)| {
                if l.connected_to.len() == 2 {
                    Some(i)
                } else {
                    None
                }
            })
            .collect::<Vec<usize>>();

        let corner = corners[orient / 2];
        self.set_light_at(corner, (0, 0));
        let mut next = self.lights[corner].connected_to[orient % 2];
        self.set_light_at(next, (1, 0));
        for x in 2..self.size {
            let idxs = self.lights[next]
                .connected_to
                .iter()
                .copied()
                .filter(|i| self.lights[*i].at.is_none() && self.lights[*i].connected_to.len() < 4)
                .collect::<Vec<usize>>();
            assert_eq!(idxs.len(), 1);
            next = idxs[0];
            self.set_light_at(next, (x as isize, 0));
        }

        for y in 1..self.size {
            for x in 0..self.size {
                let idx = *self.light_map.get(&(x, y - 1)).unwrap();
                let next = self.last_unmapped(idx).unwrap();
                self.set_light_at(next, (x, y));
            }
        }

        let mid = self.size / 2;
        return *self.light_map.get(&(mid, mid)).unwrap();
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let middle = self.place_lights(0);
        Ok(middle.into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let (positions, look_for): ([(isize, isize); 3], usize) = if self.size == 3 {
            ([(11, 20), (10, 22), (12, 20)], 7)
        } else {
            ([(47, 30), (29, 59), (56, 35)], 2026)
        };

        'scan: for orient in 0..8 {
            self.place_lights(orient);

            for i in 0..2 {
                let delta_x = positions[i + 1].0 - positions[i].0;
                let delta_y = positions[i + 1].1 - positions[i].1;

                let a = self.lights[i + 1].at.unwrap();
                let b = self.lights[i + 2].at.unwrap();

                if a.0 + delta_x != b.0 || a.1 + delta_y != b.1 {
                    continue 'scan;
                }
            }

            let p1 = self.lights[1].at.unwrap();
            let delta_x = positions[0].0 - p1.0;
            let delta_y = positions[0].1 - p1.1;

            for l in self.lights.iter_mut() {
                if let Some(mut at) = l.at {
                    at.0 += delta_x;
                    at.1 += delta_y;
                    l.at = Some(at);
                }
            }

            let at = self.lights[look_for].at.unwrap();
            return Ok(format!("{},{}", at.0, at.1).into());
        }
        Err(Error::Unsolved)
    }
}

impl helper::Runner for Day06 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        let mut instructions: HashMap<usize, HashSet<usize>> = HashMap::default();
        for line in lines.iter() {
            let (from, to) = line.split_once("-").unwrap();
            let from: usize = from.parse()?;
            for to in to.split(",") {
                let to: usize = to.parse()?;
                instructions.entry(from).or_default().insert(to);
                instructions.entry(to).or_default().insert(from);
            }
        }
        self.lights
            .resize(instructions.keys().max().unwrap() + 1, Default::default());
        for (from, to) in instructions.iter() {
            let mut to: Vec<usize> = to.iter().copied().collect();
            to.sort();
            self.lights[*from] = Light {
                connected_to: to,
                at: None,
            };
        }

        self.size = (instructions.len() as f64).sqrt() as isize;
        assert_eq!(self.size * self.size, instructions.len() as isize);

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
