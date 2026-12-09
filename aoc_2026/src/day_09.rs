#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Blocked,
    Damaged,
    Connected([bool; 4]),
}

impl Cell {
    fn char(&self) -> char {
        match self {
            Self::Blocked => '#',
            Self::Damaged => '.',
            Self::Connected([true, true, false, false]) => '|',
            Self::Connected([false, false, true, true]) => '-',
            Self::Connected([true, false, false, false]) => '^',
            Self::Connected([false, true, false, false]) => 'V',
            Self::Connected([false, false, true, false]) => '<',
            Self::Connected([false, false, false, true]) => '>',
            Self::Connected([false, true, false, true]) => 'F',
            Self::Connected([false, true, true, false]) => '7',
            Self::Connected([true, false, false, true]) => 'L',
            Self::Connected([true, false, true, false]) => 'J',
            _ => '?',
        }
    }

    fn time_to_print(&self) -> usize {
        match self.char() {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        }
    }

    fn blocked_from(&self, dir: usize) -> bool {
        match self {
            Self::Blocked => true,
            Self::Damaged => false,
            Self::Connected(conns) => !conns[dir],
        }
    }

    fn connected_to(&self, dir: usize) -> bool {
        match self {
            Self::Blocked => false,
            Self::Damaged => false,
            Self::Connected(conns) => conns[dir],
        }
    }
}

#[derive(Default)]
pub struct Day09 {
    cells: Vec<Vec<Cell>>,
    expected_wires: usize,
}

impl Day09 {
    pub fn new() -> Self {
        Self::default()
    }

    fn fill_in_easy(&mut self) {
        let mut changed = true;
        while changed {
            changed = false;
            for y in 1..self.cells.len() - 1 {
                for x in 1..self.cells[y].len() - 1 {
                    if self.cells[y][x] == Cell::Damaged {
                        let connected = [
                            !self.cells[y - 1][x].blocked_from(1),
                            !self.cells[y + 1][x].blocked_from(0),
                            !self.cells[y][x - 1].blocked_from(3),
                            !self.cells[y][x + 1].blocked_from(2),
                        ];
                        if connected.iter().filter(|c| **c).count() == 2 {
                            self.cells[y][x] = Cell::Connected(connected);
                            changed = true;
                            continue;
                        }

                        let connected = [
                            self.cells[y - 1][x].connected_to(1),
                            self.cells[y + 1][x].connected_to(0),
                            self.cells[y][x - 1].connected_to(3),
                            self.cells[y][x + 1].connected_to(2),
                        ];
                        if connected.iter().filter(|c| **c).count() == 2 {
                            self.cells[y][x] = Cell::Connected(connected);
                            changed = true;
                            continue;
                        }
                    }
                }
            }
        }
    }

    fn flood_fill(
        &mut self,
        x: usize,
        y: usize,
        damaged: &mut Vec<(usize, usize)>,
        possible: &mut Vec<Vec<Cell>>,
    ) {
        if damaged.contains(&(x, y)) {
            return;
        }
        damaged.push((x, y));
        possible.push(Vec::new());

        let mut i = damaged.len() - 1;
        while i < damaged.len() {
            let (x, y) = damaged[i];
            for (x, y) in [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)] {
                if self.cells[y][x] == Cell::Damaged && !damaged.contains(&(x, y)) {
                    damaged.push((x, y));
                    possible.push(Vec::new());
                }
            }
            i += 1;
        }
    }

    fn fill_in_flood(&mut self) {
        let mut damaged: Vec<(usize, usize)> = Vec::new();
        let mut possible: Vec<Vec<Cell>> = Vec::new();
        for y in 1..self.cells.len() - 1 {
            for x in 1..self.cells[y].len() - 1 {
                if self.cells[y][x] == Cell::Damaged {
                    self.flood_fill(x, y, &mut damaged, &mut possible);
                }
            }
        }

        let shapes = [
            [false, true, false, true], // F
            [false, true, true, false], // 7
            [true, false, false, true], // L
            [true, false, true, false], // J
            [true, true, false, false], // |
            [false, false, true, true], // -
        ];

        let mut cur = 0;
        loop {
            if cur == damaged.len() {
                return;
            }
            let (x, y) = damaged[cur];
            if possible[cur].is_empty() {
                self.cells[y][x] = Cell::Damaged;
                let blocked = [
                    self.cells[y - 1][x].blocked_from(1),
                    self.cells[y + 1][x].blocked_from(0),
                    self.cells[y][x - 1].blocked_from(3),
                    self.cells[y][x + 1].blocked_from(2),
                ];
                let connected = [
                    self.cells[y - 1][x].connected_to(1),
                    self.cells[y + 1][x].connected_to(0),
                    self.cells[y][x - 1].connected_to(3),
                    self.cells[y][x + 1].connected_to(2),
                ];

                'shapes: for shape in shapes.iter() {
                    for i in 0..4 {
                        if shape[i] && blocked[i] {
                            continue 'shapes;
                        }
                        if !shape[i] && connected[i] {
                            continue 'shapes;
                        }
                    }
                    possible[cur].push(Cell::Connected(*shape));
                }
            }

            if possible[cur].is_empty() {
                assert!(cur != 0, "Cannot solve");
                cur -= 1;
            } else {
                loop {
                    let idx = match possible[cur].iter().position(|c| *c == self.cells[y][x]) {
                        Some(idx) => idx + 1,
                        None => 0,
                    };
                    if idx == possible[cur].len() {
                        possible[cur].clear();
                        self.cells[y][x] = Cell::Damaged;
                        cur -= 1;
                    } else {
                        self.cells[y][x] = possible[cur][idx];
                        if self.check_bad_loop(x, y) {
                            continue;
                        }
                        cur += 1;
                    }
                    break;
                }
            }
        }
    }

    fn check_bad_loop(&self, sx: usize, sy: usize) -> bool {
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut possible: Vec<(usize, usize)> = Vec::new();
        path.push((sx, sy));
        let mut i = 0;
        let (mut lx, mut ly) = (0, 0);
        while i < path.len() {
            let (x, y) = path[i];
            possible.clear();

            for (d1, d2, x1, y1) in [
                (0, 1, x, y - 1),
                (1, 0, x, y + 1),
                (2, 3, x - 1, y),
                (3, 2, x + 1, y),
            ] {
                match (self.cells[y][x], self.cells[y1][x1]) {
                    (Cell::Connected(c1), Cell::Connected(c2)) => {
                        if c1[d1] && c2[d2] {
                            if x1 != lx || y1 != ly {
                                possible.push((x1, y1));
                            }
                        }
                    }
                    _ => {}
                }
            }

            match possible.len() {
                2 => {
                    if i == 0 {
                        path.push(possible[0]);
                    } else {
                        panic!();
                    }
                }
                1 => {
                    if possible[0] == (sx, sy) {
                        return path.len() != self.expected_wires;
                    } else {
                        path.push(possible[0]);
                    }
                }
                0 => return false,
                _ => unreachable!(),
            }
            lx = x;
            ly = y;
            i += 1;
        }

        unreachable!();
    }

    fn cost_to_print(&self) -> usize {
        self.cells
            .iter()
            .enumerate()
            .skip(1)
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .skip(1)
                    .map(|(x, cell)| cell.time_to_print() * (1 + (1000 * (x - 1)) + (y - 1)))
                    .sum::<usize>()
            })
            .sum::<usize>()
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        self.fill_in_easy();
        Ok(self.cost_to_print().into())
    }

    fn part2(&mut self) -> Result<helper::RunOutput, Error> {
        self.fill_in_easy();
        self.fill_in_flood();
        Ok(self.cost_to_print().into())
    }
}

impl helper::Runner for Day09 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        self.cells.push(vec![Cell::Blocked; lines[0].len() + 2]);
        for line in lines.iter() {
            let mut row = Vec::new();
            row.push(Cell::Blocked);
            for c in line.chars() {
                row.push(match c {
                    '#' => Cell::Blocked,
                    '.' => Cell::Damaged,
                    '|' => Cell::Connected([true, true, false, false]),
                    '-' => Cell::Connected([false, false, true, true]),
                    'F' => Cell::Connected([false, true, false, true]),
                    '7' => Cell::Connected([false, true, true, false]),
                    'L' => Cell::Connected([true, false, false, true]),
                    'J' => Cell::Connected([true, false, true, false]),
                    _ => return Err(Error::InvalidInput(line.into())),
                });
            }
            row.push(Cell::Blocked);
            self.cells.push(row);
        }
        self.cells.push(vec![Cell::Blocked; lines[0].len() + 2]);

        self.expected_wires = self
            .cells
            .iter()
            .flatten()
            .filter(|c| **c != Cell::Blocked)
            .count();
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
