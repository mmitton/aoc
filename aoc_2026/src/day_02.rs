#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

const WAYPOINTS: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

#[derive(Default)]
pub struct Day02 {
    waypoints: HashMap<char, Vec<usize>>,
    program: Vec<char>,
}

impl Day02 {
    pub fn new() -> Self {
        let mut waypoints: HashMap<char, Vec<usize>> = HashMap::default();

        for (i, c) in WAYPOINTS.chars().enumerate() {
            waypoints.entry(c).or_default().push(i);
        }
        Self {
            waypoints,
            program: Vec::new(),
        }
    }

    fn find_len_pos(&self, mut len: usize, mut pos: usize, next: char) -> (usize, usize) {
        let waypoint_positions = &self.waypoints[&next];
        match waypoint_positions.iter().filter(|p| **p > pos).next() {
            Some(p) => {
                len += p - pos;
                pos = *p;
            }
            None => {
                len += WAYPOINTS.len() - pos;
                len += waypoint_positions[0];
                pos = waypoint_positions[0];
            }
        }

        (len, pos)
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        let mut pos = self.waypoints[&'r'][0];
        let mut len = 0;

        for next in self.program.iter() {
            (len, pos) = self.find_len_pos(len, pos, *next);
        }

        Ok(len.into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        let mut remaining: HashMap<char, usize> = HashMap::default();
        for c in self.program.iter() {
            *remaining.entry(*c).or_default() += 1;
        }
        let mut pos = self.waypoints[&'r'][0];
        let mut len = 0;
        let mut next: Vec<(usize, usize, char)> = Vec::new();

        while !remaining.is_empty() {
            next.clear();
            for c in remaining.keys() {
                let (next_len, next_pos) = self.find_len_pos(len, pos, *c);
                next.push((next_len, next_pos, *c));
            }
            next.sort();
            let (next_len, next_pos, next_waypoint) = next.pop().unwrap();
            len = next_len;
            pos = next_pos;

            if remaining[&next_waypoint] == 1 {
                remaining.remove(&next_waypoint);
            } else {
                *remaining.get_mut(&next_waypoint).unwrap() -= 1;
            }
        }

        Ok(len.into())
    }
}

impl helper::Runner for Day02 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        assert_eq!(lines.len(), 1);
        self.program.extend(lines[0].chars());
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
