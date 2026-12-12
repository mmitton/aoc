#[allow(unused_imports)]
use helper::{Error, HashMap, HashSet, Lines, LinesOpt, print, println};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque, hash_map::Entry};

const PORTAL_LIMIT: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

type Portal = (Side, usize);

#[derive(Default, Clone)]
struct RoomGraph {
    portals: Vec<Portal>,
    portal_idx: HashMap<Portal, usize>,
    dists: Vec<Vec<(usize, usize)>>,
}

struct CompositeGraph {
    adj: Vec<Vec<(usize, usize)>>,
    outer: Vec<(Portal, usize)>,
}

#[derive(Default)]
pub struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundain: Vec<Vec<char>>,
}

impl Room {
    #[allow(dead_code)]
    fn debug(&self) {
        println!();
        println!("Room {}", self.name);
        println!();
        println!("recursive");
        for r in self.recursive.iter() {
            for c in r.iter() {
                print!("{c}");
            }
            println!();
        }
        println!();
        println!("mundain");
        for r in self.mundain.iter() {
            for c in r.iter() {
                print!("{c}");
            }
            println!();
        }
    }

    fn build_base_graph(&self) -> RoomGraph {
        let height = self.mundain.len();
        let width = self.mundain[0].len();

        let mut cell_portals: HashMap<(usize, usize), Vec<Portal>> = HashMap::default();
        for y in 0..height {
            for x in 0..width {
                if self.mundain[y][x] != '.' {
                    continue;
                }
                let mut ps = Vec::new();
                if x == 0 {
                    ps.push((Side::Left, y));
                }
                if x == width - 1 {
                    ps.push((Side::Right, y));
                }
                if y == 0 {
                    ps.push((Side::Top, x));
                }
                if y == height - 1 {
                    ps.push((Side::Bottom, x));
                }
                if !ps.is_empty() {
                    cell_portals.insert((x, y), ps);
                }
            }
        }

        let mut raw_edges: HashMap<Portal, Vec<(Portal, usize)>> = HashMap::default();
        let mut work = VecDeque::new();
        let mut seen = vec![vec![false; width]; height];

        for (&(sx, sy), start_portals) in cell_portals.iter() {
            // Allow 0-step turns on corner cells (or 1-wide/1-tall rooms).
            for &sp in start_portals {
                for &tp in start_portals {
                    if sp != tp {
                        raw_edges.entry(sp).or_default().push((tp, 0));
                    }
                }
            }

            for row in seen.iter_mut() {
                row.fill(false);
            }
            work.clear();
            work.push_back((sx, sy, 0usize));
            seen[sy][sx] = true;

            while let Some((x, y, d)) = work.pop_front() {
                for (nx, ny) in [
                    (x.wrapping_sub(1), y),
                    (x.wrapping_add(1), y),
                    (x, y.wrapping_sub(1)),
                    (x, y.wrapping_add(1)),
                ] {
                    if nx >= width || ny >= height || seen[ny][nx] || self.mundain[ny][nx] != '.' {
                        continue;
                    }
                    seen[ny][nx] = true;
                    let nd = d + 1;

                    if let Some(target_portals) = cell_portals.get(&(nx, ny)) {
                        for &sp in start_portals {
                            for &tp in target_portals {
                                raw_edges.entry(sp).or_default().push((tp, nd));
                            }
                        }
                    }

                    // Continue BFS through perimeter cells instead of stopping at them.
                    work.push_back((nx, ny, nd));
                }
            }
        }

        let mut portals: Vec<Portal> = raw_edges
            .iter()
            .filter(|(_, edges)| !edges.is_empty())
            .map(|(&p, _)| p)
            .collect();
        portals.sort_unstable();

        let mut portal_idx = HashMap::default();
        for (i, &p) in portals.iter().enumerate() {
            portal_idx.insert(p, i);
        }

        let mut dists = vec![Vec::new(); portals.len()];
        for (i, &p) in portals.iter().enumerate() {
            if let Some(edges) = raw_edges.get(&p) {
                for &(tp, d) in edges {
                    if let Some(&j) = portal_idx.get(&tp) {
                        dists[i].push((j, d));
                    }
                }
            }
        }

        RoomGraph {
            portals,
            portal_idx,
            dists,
        }
    }
}

fn build_composite_graph(
    room: &Room,
    prev: &HashMap<char, RoomGraph>,
    sub_w: usize,
    sub_h: usize,
) -> CompositeGraph {
    let rec_h = room.recursive.len();
    let rec_w = room.recursive[0].len();

    let mut base_id = vec![vec![0usize; rec_w]; rec_h];
    let mut num_nodes = 0usize;
    for gy in 0..rec_h {
        for gx in 0..rec_w {
            base_id[gy][gx] = num_nodes;
            if let Some(g) = prev.get(&room.recursive[gy][gx]) {
                num_nodes += g.portals.len();
            }
        }
    }

    let mut adj = vec![Vec::new(); num_nodes];
    let mut outer = Vec::new();

    for gy in 0..rec_h {
        for gx in 0..rec_w {
            let Some(g) = prev.get(&room.recursive[gy][gx]) else {
                continue;
            };
            let b = base_id[gy][gx];

            // Internal shortest-path edges from the previous level.
            for (u_local, edges) in g.dists.iter().enumerate() {
                let u = b + u_local;
                for &(v_local, d) in edges {
                    adj[u].push((b + v_local, d));
                }
            }

            // Expose portals on the outer boundary of this room.
            for (u_local, &(side, off)) in g.portals.iter().enumerate() {
                let u = b + u_local;
                match side {
                    Side::Left if gx == 0 => {
                        outer.push(((Side::Left, gy * sub_h + off), u));
                    }
                    Side::Right if gx + 1 == rec_w => {
                        outer.push(((Side::Right, gy * sub_h + off), u));
                    }
                    Side::Top if gy == 0 => {
                        outer.push(((Side::Top, gx * sub_w + off), u));
                    }
                    Side::Bottom if gy + 1 == rec_h => {
                        outer.push(((Side::Bottom, gx * sub_w + off), u));
                    }
                    _ => {}
                }
            }

            // Connect right boundary of (gx, gy) to left boundary of (gx + 1, gy).
            if gx + 1 < rec_w {
                if let Some(right_g) = prev.get(&room.recursive[gy][gx + 1]) {
                    let rb = base_id[gy][gx + 1];
                    for (u_local, &(side, off)) in g.portals.iter().enumerate() {
                        if side == Side::Right {
                            if let Some(&v_local) = right_g.portal_idx.get(&(Side::Left, off)) {
                                let u = b + u_local;
                                let v = rb + v_local;
                                adj[u].push((v, 1));
                                adj[v].push((u, 1));
                            }
                        }
                    }
                }
            }

            // Connect bottom boundary of (gx, gy) to top boundary of (gx, gy + 1).
            if gy + 1 < rec_h {
                if let Some(bot_g) = prev.get(&room.recursive[gy + 1][gx]) {
                    let bb = base_id[gy + 1][gx];
                    for (u_local, &(side, off)) in g.portals.iter().enumerate() {
                        if side == Side::Bottom {
                            if let Some(&v_local) = bot_g.portal_idx.get(&(Side::Top, off)) {
                                let u = b + u_local;
                                let v = bb + v_local;
                                adj[u].push((v, 1));
                                adj[v].push((u, 1));
                            }
                        }
                    }
                }
            }
        }
    }

    CompositeGraph { adj, outer }
}

fn estimate_outer_portals(room: &Room, prev: &HashMap<char, RoomGraph>) -> usize {
    let rec_h = room.recursive.len();
    let rec_w = room.recursive[0].len();
    let mut count = 0usize;

    for gy in 0..rec_h {
        for gx in 0..rec_w {
            if gx != 0 && gx + 1 != rec_w && gy != 0 && gy + 1 != rec_h {
                continue;
            }
            let Some(g) = prev.get(&room.recursive[gy][gx]) else {
                continue;
            };
            for &(side, _) in g.portals.iter() {
                let is_outer = (side == Side::Left && gx == 0)
                    || (side == Side::Right && gx + 1 == rec_w)
                    || (side == Side::Top && gy == 0)
                    || (side == Side::Bottom && gy + 1 == rec_h);
                if is_outer {
                    count += 1;
                }
            }
        }
    }

    count
}

fn contract_room(
    room: &Room,
    prev: &HashMap<char, RoomGraph>,
    sub_w: usize,
    sub_h: usize,
) -> RoomGraph {
    let comp = build_composite_graph(room, prev, sub_w, sub_h);
    let num_nodes = comp.adj.len();
    let num_outer = comp.outer.len();
    if num_outer == 0 {
        return RoomGraph::default();
    }

    let mut outer_dists = vec![Vec::new(); num_outer];
    let mut dist = vec![usize::MAX; num_nodes];
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();

    for (src_idx, &(_, src_node)) in comp.outer.iter().enumerate() {
        dist.fill(usize::MAX);
        heap.clear();
        dist[src_node] = 0;
        heap.push(Reverse((0, src_node)));

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            for &(v, w) in comp.adj[u].iter() {
                let nd = d + w;
                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push(Reverse((nd, v)));
                }
            }
        }

        for (dst_idx, &(_, dst_node)) in comp.outer.iter().enumerate() {
            if dst_idx != src_idx && dist[dst_node] != usize::MAX {
                outer_dists[src_idx].push((dst_idx, dist[dst_node]));
            }
        }
    }

    let mut keep_map = vec![None; num_outer];
    let mut portals = Vec::new();
    let mut portal_idx = HashMap::default();
    for (old_i, &(portal, _)) in comp.outer.iter().enumerate() {
        if !outer_dists[old_i].is_empty() {
            let new_i = portals.len();
            keep_map[old_i] = Some(new_i);
            portals.push(portal);
            portal_idx.insert(portal, new_i);
        }
    }

    let mut dists = vec![Vec::new(); portals.len()];
    for (old_i, edges) in outer_dists.into_iter().enumerate() {
        if let Some(new_i) = keep_map[old_i] {
            for (old_j, d) in edges {
                if let Some(new_j) = keep_map[old_j] {
                    dists[new_i].push((new_j, d));
                }
            }
        }
    }

    RoomGraph {
        portals,
        portal_idx,
        dists,
    }
}

fn solve_top_level(
    room: &Room,
    prev: &HashMap<char, RoomGraph>,
    sub_w: usize,
    sub_h: usize,
) -> Option<usize> {
    let comp = build_composite_graph(room, prev, sub_w, sub_h);
    let num_nodes = comp.adj.len();
    let mut dist = vec![usize::MAX; num_nodes];
    let mut is_goal = vec![false; num_nodes];
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();

    for &((side, _), node) in comp.outer.iter() {
        if side == Side::Left && dist[node] > 0 {
            dist[node] = 0;
            heap.push(Reverse((0, node)));
        }
        if side == Side::Right {
            is_goal[node] = true;
        }
    }

    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        if is_goal[u] {
            return Some(d);
        }
        for &(v, w) in comp.adj[u].iter() {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }

    None
}

#[derive(Default)]
pub struct Day12 {
    rooms: HashMap<char, Room>,
    width: usize,
    height: usize,
    recursions: usize,
}

impl Day12 {
    pub fn new() -> Self {
        Self::default()
    }

    fn super_room_name(
        &self,
        mut gx: usize,
        mut gy: usize,
        rem_levels: usize,
        rec_w: usize,
        rec_h: usize,
        coords: &mut Vec<(usize, usize)>,
    ) -> Option<char> {
        coords.clear();
        for _ in 0..rem_levels {
            coords.push((gx % rec_w, gy % rec_h));
            gx /= rec_w;
            gy /= rec_h;
        }

        let mut name = 'T';
        for &(x, y) in coords.iter().rev() {
            let room = self.rooms.get(&name)?;
            name = room.recursive[y][x];
        }
        Some(name)
    }

    fn astar_over_super_rooms(
        &self,
        graphs: &HashMap<char, RoomGraph>,
        rem_levels: usize,
        sub_w: usize,
        _sub_h: usize,
        rec_w: usize,
        rec_h: usize,
    ) -> Option<usize> {
        let grid_w = rec_w.pow(rem_levels as u32);
        let grid_h = rec_h.pow(rem_levels as u32);
        let final_width = grid_w * sub_w;

        let heuristic = |gx: usize, portal: Portal| -> usize {
            let x = match portal.0 {
                Side::Left => gx * sub_w,
                Side::Right => gx * sub_w + sub_w - 1,
                Side::Top | Side::Bottom => gx * sub_w + portal.1,
            };
            (final_width - 1).saturating_sub(x)
        };

        let mut best: HashMap<(usize, usize, usize), usize> = HashMap::default();
        let mut heap: BinaryHeap<Reverse<(usize, usize, usize, usize, usize)>> = BinaryHeap::new();
        let mut coords = Vec::new();

        for gy in 0..grid_h {
            let Some(name) = self.super_room_name(0, gy, rem_levels, rec_w, rec_h, &mut coords)
            else {
                continue;
            };
            let Some(g_room) = graphs.get(&name) else {
                continue;
            };
            for (p_idx, &portal) in g_room.portals.iter().enumerate() {
                if portal.0 == Side::Left {
                    let h = heuristic(0, portal);
                    best.insert((0, gy, p_idx), 0);
                    heap.push(Reverse((h, 0, 0, gy, p_idx)));
                }
            }
        }

        let mut best_goal = usize::MAX;
        while let Some(Reverse((_f, g, gx, gy, p_idx))) = heap.pop() {
            if gx == usize::MAX {
                return Some(g);
            }
            if best.get(&(gx, gy, p_idx)).copied().unwrap_or(usize::MAX) < g {
                continue;
            }

            let Some(name) = self.super_room_name(gx, gy, rem_levels, rec_w, rec_h, &mut coords)
            else {
                continue;
            };
            let Some(g_room) = graphs.get(&name) else {
                continue;
            };

            for &(exit_idx, d) in g_room.dists[p_idx].iter() {
                let (exit_side, off) = g_room.portals[exit_idx];
                if exit_side == Side::Right && gx + 1 == grid_w {
                    let gd = g + d;
                    if gd < best_goal {
                        best_goal = gd;
                        heap.push(Reverse((gd, gd, usize::MAX, 0, 0)));
                    }
                    continue;
                }

                let Some((nx, ny, enter_side)) = (match exit_side {
                    Side::Left if gx > 0 => Some((gx - 1, gy, Side::Right)),
                    Side::Right if gx + 1 < grid_w => Some((gx + 1, gy, Side::Left)),
                    Side::Top if gy > 0 => Some((gx, gy - 1, Side::Bottom)),
                    Side::Bottom if gy + 1 < grid_h => Some((gx, gy + 1, Side::Top)),
                    _ => None,
                }) else {
                    continue;
                };

                let Some(n_name) =
                    self.super_room_name(nx, ny, rem_levels, rec_w, rec_h, &mut coords)
                else {
                    continue;
                };
                let Some(n_room) = graphs.get(&n_name) else {
                    continue;
                };
                let Some(&enter_idx) = n_room.portal_idx.get(&(enter_side, off)) else {
                    continue;
                };

                let ng = g + d + 1;
                match best.entry((nx, ny, enter_idx)) {
                    Entry::Occupied(mut o) => {
                        if *o.get() <= ng {
                            continue;
                        }
                        o.insert(ng);
                    }
                    Entry::Vacant(v) => {
                        v.insert(ng);
                    }
                }

                let h = heuristic(nx, (enter_side, off));
                heap.push(Reverse((ng + h, ng, nx, ny, enter_idx)));
            }
        }

        None
    }

    fn solve(&self, recursions: usize) -> Option<usize> {
        let top_room = self.rooms.get(&'T')?;
        let rec_h = top_room.recursive.len();
        let rec_w = top_room.recursive[0].len();
        let target_level = recursions + 1;

        // Track which rooms are actually referenced at each level.
        let mut needed_at: Vec<HashSet<char>> = vec![HashSet::default(); target_level + 1];
        needed_at[target_level].insert('T');
        for level in (1..=target_level).rev() {
            let mut next_needed = HashSet::default();
            for &name in needed_at[level].iter() {
                if let Some(room) = self.rooms.get(&name) {
                    for row in room.recursive.iter() {
                        for &child in row.iter() {
                            next_needed.insert(child);
                        }
                    }
                }
            }
            needed_at[level - 1] = next_needed;
        }

        // Level 0: mundane rooms.
        let mut graphs: HashMap<char, RoomGraph> = HashMap::default();
        for &name in needed_at[0].iter() {
            if let Some(room) = self.rooms.get(&name) {
                graphs.insert(name, room.build_base_graph());
            }
        }

        let mut sub_w = self.width;
        let mut sub_h = self.height;
        let mut contracted_level = 0usize;

        for level in 1..=target_level {
            if level == target_level {
                return solve_top_level(top_room, &graphs, sub_w, sub_h);
            }

            let max_outer = needed_at[level]
                .iter()
                .filter_map(|name| self.rooms.get(name))
                .map(|room| estimate_outer_portals(room, &graphs))
                .max()
                .unwrap_or(0);

            // If perimeter portals grow too wide, switch to multi-source A* over super-rooms.
            if max_outer > PORTAL_LIMIT {
                break;
            }

            let mut next_graphs = HashMap::default();
            for &name in needed_at[level].iter() {
                if let Some(room) = self.rooms.get(&name) {
                    next_graphs.insert(name, contract_room(room, &graphs, sub_w, sub_h));
                }
            }

            graphs = next_graphs;
            sub_w *= rec_w;
            sub_h *= rec_h;
            contracted_level = level;
        }

        let rem_levels = target_level - contracted_level;
        self.astar_over_super_rooms(&graphs, rem_levels, sub_w, sub_h, rec_w, rec_h)
    }

    fn part1(&mut self) -> Result<helper::RunOutput, Error> {
        self.recursions = 8;
        match self.solve(self.recursions) {
            Some(best) => Ok(best.into()),
            None => Err(Error::Unsolved),
        }
    }
}

impl helper::Runner for Day12 {
    fn parse(&mut self, file: &[u8], _part: u8) -> Result<(), Error> {
        let lines = Lines::from_bufread(file, LinesOpt::RAW)?;
        let mut lines = lines.iter();
        while let Some(line) = lines.next() {
            let mut room = Room::default();
            room.name = line
                .strip_prefix("Room \"")
                .unwrap()
                .chars()
                .next()
                .unwrap();
            lines.next();
            while let Some(line) = lines.next() {
                if line.is_empty() {
                    break;
                }

                room.recursive.push(line.chars().collect());
            }

            while let Some(line) = lines.next() {
                if line.is_empty() {
                    break;
                }

                room.mundain.push(line.chars().collect());
            }

            lines.next();
            self.width = room.mundain[0].len();
            self.height = room.mundain.len();
            self.rooms.insert(room.name, room);
        }

        Ok(())
    }

    fn run_part(&mut self, part: u8) -> Result<helper::RunOutput, Error> {
        match part {
            1 => self.part1(),
            _ => Err(Error::Skipped),
        }
    }
}
