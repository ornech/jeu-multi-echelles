//! The growth of a port (section 3.3): the reception hall first, then the docks quarter on one of
//! its sides and the living quarter on the others. Each addition takes the free connector nearest
//! on foot to what it serves; the draw only breaks ties. Openings left over are walled.

use crate::recipe::Clearance;
use crate::{Connector, Error, Module, Recipe, Rect, Side, fingerprint, refuse};
use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};
use starting_world::settlements::Settlement;
use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The part of the port a module belongs to; only the hall joins the two quarters.
/// A segment of the emergency link: module, quarter turns, place, entry and exit connectors.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quarter {
    Centre,
    Docks,
    Living,
    /// The link between the two quarters, closed in normal times.
    Emergency,
}

/// A module in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub function: String,
    /// Original numbered dock when this is the terminal module of a berth.
    pub dock_number: Option<u32>,
    /// The module drawn, and its clockwise quarter turns.
    pub module: String,
    pub turns: u64,
    pub rect: Rect,
    /// Its connectors in the plan, each with the module it joins, if any.
    pub joints: Vec<(Connector, Option<usize>)>,
    pub places: Vec<String>,
    pub quarter: Quarter,
}

/// The plan of one port; the reception hall is its first module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub modules: Vec<Placed>,
}

impl Port {
    /// The sequence of joined functions, whatever the orientation of the plan: two ports of the
    /// same shape have the same text.
    pub fn shape(&self) -> String {
        (0..4)
            .map(|turn| self.branch(0, None, turn, &mut vec![false; self.modules.len()]))
            .min()
            .unwrap_or_default()
    }

    /// The text of the tree hanging from `at`; `turn` orients the centre. A joint back to a
    /// module already written (the emergency link closes a loop) is written `~`.
    fn branch(&self, at: usize, from: Option<usize>, turn: u64, seen: &mut Vec<bool>) -> String {
        seen[at] = true;
        let module = &self.modules[at];
        let turn = match module.joints.iter().find(|(_, peer)| *peer == from) {
            // The joint it hangs from is brought to the north.
            Some((joint, _)) if from.is_some() => (4 - joint.side as u64) % 4,
            _ => turn,
        };
        let mut children: Vec<(Side, i64, i64, usize)> = module
            .joints
            .iter()
            .filter_map(|(joint, peer)| {
                let peer = (*peer).filter(|peer| Some(*peer) != from)?;
                let (mut x, mut y) = (joint.x - module.rect.x, joint.y - module.rect.y);
                for _ in 0..turn {
                    (x, y) = (-y, x);
                }
                Some((joint.side.turned(turn), x, y, peer))
            })
            .collect();
        children.sort();
        let mut inner = Vec::new();
        for (side, _, _, peer) in children {
            let text = if seen[peer] {
                "~".to_string()
            } else {
                self.branch(peer, Some(at), 0, seen)
            };
            inner.push(format!("{}{}", side as u8, text));
        }
        format!(
            "{}[{}]({})",
            module.function,
            module.places.join(","),
            inner.join(",")
        )
    }

    /// The walking distances, in millimetres, from `sources` to every connector.
    fn distances(&self, sources: &[Free]) -> Vec<Vec<i64>> {
        distances(&self.modules, sources)
    }
}

/// The draws of one attempt for one base.
#[derive(Clone)]
struct Draws {
    key: DrawKey,
    next: u64,
}

impl Draws {
    /// A value below `bound`, which is not zero.
    fn below(&mut self, bound: usize) -> usize {
        let value = bounded(&self.key, self.next, bound.max(1) as u64);
        self.next += 1;
        value.map_or(0, |v| v as usize)
    }

    fn shuffled<T>(&mut self, mut items: Vec<T>) -> Vec<T> {
        for last in (1..items.len()).rev() {
            let other = self.below(last + 1);
            items.swap(last, other);
        }
        items
    }
}

/// A connector of the plan: (module, joint).
type Free = (usize, usize);

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Walking distances over the connectors: straight across a module, nothing through a door.
fn distances(plan: &[Placed], sources: &[Free]) -> Vec<Vec<i64>> {
    let mut best: Vec<Vec<i64>> = plan
        .iter()
        .map(|placed| vec![i64::MAX; placed.joints.len()])
        .collect();
    let mut next = BinaryHeap::new();
    for &(module, joint) in sources {
        best[module][joint] = 0;
        next.push(Reverse((0, module, joint)));
    }
    while let Some(Reverse((distance, module, joint))) = next.pop() {
        if distance > best[module][joint] {
            continue;
        }
        let (at, peer) = plan[module].joints[joint];
        let mut reach = |module: usize, joint: usize, distance: i64| {
            if plan[module].quarter == Quarter::Emergency {
                return;
            }
            if distance < best[module][joint] {
                best[module][joint] = distance;
                next.push(Reverse((distance, module, joint)));
            }
        };
        for (other, (to, _)) in plan[module].joints.iter().enumerate() {
            if other != joint {
                let (dx, dy) = (to.x - at.x, to.y - at.y);
                reach(module, other, distance + span(dx, dy));
            }
        }
        if let Some(peer) = peer {
            for (other, (to, back)) in plan[peer].joints.iter().enumerate() {
                if *back == Some(module) && to.x == at.x && to.y == at.y {
                    reach(peer, other, distance);
                }
            }
        }
    }
    best
}

/// The straight length of a step of `dx` by `dy`.
fn span(dx: i64, dy: i64) -> i64 {
    match (dx, dy) {
        (0, d) | (d, 0) => d.abs(),
        _ => (dx * dx + dy * dy).isqrt(),
    }
}

/// The walk from `door` to `opening` over the modules from `first` on, which hang from it.
fn walk_out(plan: &[Placed], door: Free, opening: Free, first: usize) -> Option<i64> {
    let mut best: Vec<Vec<i64>> = plan[first..]
        .iter()
        .map(|placed| vec![i64::MAX; placed.joints.len()])
        .collect();
    let mut next = BinaryHeap::new();
    best[door.0 - first][door.1] = 0;
    next.push(Reverse((0, door.0, door.1)));
    while let Some(Reverse((distance, module, joint))) = next.pop() {
        if distance > best[module - first][joint] {
            continue;
        }
        let (at, peer) = plan[module].joints[joint];
        if peer == Some(opening.0) && module == plan[opening.0].joints[opening.1].1? {
            let (to, _) = plan[opening.0].joints[opening.1];
            if to.x == at.x && to.y == at.y {
                return Some(distance);
            }
        }
        let mut reach = |module: usize, joint: usize, distance: i64| {
            if distance < best[module - first][joint] {
                best[module - first][joint] = distance;
                next.push(Reverse((distance, module, joint)));
            }
        };
        for (other, (to, _)) in plan[module].joints.iter().enumerate() {
            if other != joint {
                let (dx, dy) = (to.x - at.x, to.y - at.y);
                reach(module, other, distance + span(dx, dy));
            }
        }
        if let Some(peer) = peer.filter(|peer| *peer >= first) {
            for (other, (to, back)) in plan[peer].joints.iter().enumerate() {
                if *back == Some(module) && to.x == at.x && to.y == at.y {
                    reach(peer, other, distance);
                }
            }
        }
    }
    None
}

/// Connector by connector, the longest of several distances.
fn worst(each: &[Vec<Vec<i64>>], plan: &[Placed]) -> Vec<Vec<i64>> {
    plan.iter()
        .enumerate()
        .map(|(module, placed)| {
            (0..placed.joints.len())
                .map(|joint| each.iter().map(|d| d[module][joint]).max().unwrap_or(0))
                .collect()
        })
        .collect()
}

#[derive(Clone)]
struct Builder<'a> {
    recipe: &'a Recipe,
    modules: &'a [Module],
    /// Each module of `modules` after zero to three quarter turns, in the same order.
    rotations: &'a [[Module; 4]],
    plan: Vec<Placed>,
    /// The clearances of the docks already placed.
    reserved: Vec<Rect>,
    draws: Draws,
    living_side: Side,
    /// The connectors of the airlocks by which each dock is entered, in the order placed.
    airlocks: Vec<Free>,
}

/// What a growth step puts at the end of its corridors.
#[derive(Clone, Copy)]
enum Payload<'p> {
    Berth(&'p [String], Clearance),
    Room(&'p str),
}

/// How the door of a candidate is judged; the lowest score wins.
#[derive(Clone, Copy)]
enum Aim<'a> {
    /// Nearest the hall.
    Hall,
    /// Nearest the farthest of these airlocks.
    Airlocks(&'a [Free]),
    /// Farthest from the hall that every airlock reaches within this distance.
    Edge(i64),
}

/// One corridor module of a chain, and the exit of the module before it that it hangs from:
/// 0 straight on, else the n-th side exit.
type Step<'m> = (&'m Module, usize);

/// A growth found, and the draws by which to build it again.
#[derive(Clone)]
struct Candidate<'m> {
    score: i64,
    /// Where its door is, so that two growths to the same door count once.
    door: (i64, i64),
    reached: u64,
    opening: Free,
    elements: Vec<Step<'m>>,
    step_draws: Vec<u64>,
    end: usize,
    payload_draws: u64,
}

/// What `options` looks for, the same at every opening.
struct Search<'m, 'p> {
    on_hall: bool,
    payload: Payload<'p>,
    aim: Aim<'p>,
    keep: usize,
    elements: Vec<&'m Module>,
    longest: Option<&'m Module>,
    straight_only: bool,
}

impl<'a> Builder<'a> {
    fn joint(&self, (module, joint): Free) -> (Connector, Option<usize>) {
        self.plan[module].joints[joint]
    }

    fn free(&self, module: usize) -> Vec<Free> {
        (0..self.plan[module].joints.len())
            .map(|joint| (module, joint))
            .filter(|at| self.joint(*at).1.is_none())
            .collect()
    }

    /// The quarter a module hung from `at` belongs to: from the hall, the living quarter on its
    /// own side and the docks on the other three; else the quarter of the module it hangs from.
    fn quarter_of(&self, at: Free) -> Quarter {
        if at.0 != 0 {
            self.plan[at.0].quarter
        } else if self.joint(at).0.side == self.living_side {
            Quarter::Living
        } else {
            Quarter::Docks
        }
    }

    /// Whether `rect` lies on the side of the hall that belongs to `quarter`: the living quarter
    /// beyond the hall's front on its side, the docks short of that front, around the other three.
    fn on_side(&self, quarter: Quarter, rect: &Rect) -> bool {
        let hall = self.plan[0].rect;
        let beyond = match self.living_side {
            Side::North => rect.y + rect.h <= hall.y,
            Side::South => rect.y >= hall.y + hall.h,
            Side::West => rect.x + rect.w <= hall.x,
            Side::East => rect.x >= hall.x + hall.w,
        };
        // The docks may pass the node's front by half a corridor, no more: the living quarter
        // keeps the whole half-plane beyond it.
        let margin = self
            .recipe
            .candidates(&self.recipe.segment, self.modules)
            .iter()
            .map(|m| m.width.min(m.height))
            .min()
            .unwrap_or(0)
            / 2;
        let short = match self.living_side {
            Side::North => rect.y >= hall.y - margin,
            Side::South => rect.y + rect.h <= hall.y + hall.h + margin,
            Side::West => rect.x >= hall.x - margin,
            Side::East => rect.x + rect.w <= hall.x + hall.w + margin,
        };
        match quarter {
            Quarter::Centre | Quarter::Emergency => true,
            Quarter::Docks => short,
            Quarter::Living => beyond,
        }
    }

    /// The free connectors of the circulations of a quarter, the hall's own if `hall`.
    fn openings(&self, quarter: Quarter, hall: bool) -> Vec<Free> {
        (0..self.plan.len())
            .filter(|module| *module != 0 || hall)
            .filter(|module| self.recipe.is_circulation(&self.plan[*module].function))
            .flat_map(|module| self.free(module))
            .filter(|at| self.quarter_of(*at) == quarter)
            .collect()
    }

    fn walks_from_hall(&self) -> Vec<Vec<i64>> {
        let hall: Vec<Free> = (0..self.plan[0].joints.len()).map(|j| (0, j)).collect();
        distances(&self.plan, &hall)
    }

    /// The farthest walk from any of `airlocks` to each connector.
    fn walks_from_airlocks(&self, airlocks: &[Free]) -> Vec<Vec<i64>> {
        let each: Vec<_> = airlocks
            .iter()
            .map(|at| distances(&self.plan, &[*at]))
            .collect();
        worst(&each, &self.plan)
    }

    /// Starts the plan with a drawn hall, turned as drawn, and draws the side of the living quarter.
    fn centre(&mut self) -> Option<()> {
        let centres = self.recipe.candidates(&self.recipe.centre, self.modules);
        let chosen = self.draws.below(centres.len());
        let turns = self.draws.below(4) as u64;
        let centre = centres.get(chosen)?.turned(turns);
        self.living_side = SIDES[self.draws.below(4)];
        self.plan.push(Placed {
            function: centre.function.clone(),
            dock_number: None,
            module: centre.name.clone(),
            turns,
            rect: Rect {
                x: 0,
                y: 0,
                w: centre.width,
                h: centre.height,
            },
            joints: centre.connectors.iter().map(|c| (*c, None)).collect(),
            places: Vec::new(),
            quarter: Quarter::Centre,
        });
        Some(())
    }

    /// Puts one of `candidates` on the free connector `at` without covering anything, the
    /// smallest first; `straight` requires a connector across from the one it enters by.
    fn attach(&mut self, at: Free, candidates: &[&Module], straight: bool) -> Option<usize> {
        let (from, _) = self.joint(at);
        let mut options = Vec::new();
        for module in candidates {
            for turn in 0..4 {
                let turned = self.rotation(module, turn);
                let continues = turned.connectors.iter().any(|o| o.side == from.side);
                for (index, c) in turned.connectors.iter().enumerate() {
                    if c.side == from.side.opposite() && (continues || !straight) {
                        options.push((turned.clone(), turn, index));
                    }
                }
            }
        }
        let mut options = self.draws.shuffled(options);
        options.sort_by_key(|(module, _, _)| module.width * module.height);
        let quarter = self.quarter_of(at);
        for (module, turns, index) in options {
            let entry = module.connectors[index];
            let rect = Rect {
                x: from.x - entry.x,
                y: from.y - entry.y,
                w: module.width,
                h: module.height,
            };
            // Only the corridors keep to their side: a room or a berth ends there.
            if self.recipe.is_circulation(&module.function) && !self.on_side(quarter, &rect) {
                continue;
            }
            let taken = self.plan.iter().map(|placed| &placed.rect);
            if taken
                .chain(&self.reserved)
                .any(|taken| taken.overlaps(&rect))
            {
                continue;
            }
            let new = self.plan.len();
            let joints = module
                .connectors
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let moved = Connector {
                        x: rect.x + c.x,
                        y: rect.y + c.y,
                        side: c.side,
                    };
                    (moved, (i == index).then_some(at.0))
                })
                .collect();
            self.plan[at.0].joints[at.1].1 = Some(new);
            self.plan.push(Placed {
                function: module.function.clone(),
                dock_number: None,
                module: module.name.clone(),
                turns,
                rect,
                joints,
                places: Vec::new(),
                quarter,
            });
            return Some(new);
        }
        None
    }

    /// Takes back every module from `len` on, and every clearance from `zones` on.
    fn undo(&mut self, len: usize, zones: usize) {
        self.plan.truncate(len);
        self.reserved.truncate(zones);
        for placed in &mut self.plan {
            for (_, peer) in &mut placed.joints {
                if peer.is_some_and(|peer| peer >= len) {
                    *peer = None;
                }
            }
        }
    }

    /// The modules of one dock from a connector, all or none, with their clearance; the
    /// connector of its airlock on the corridor.
    fn berth(&mut self, at: Free, functions: &[String], clearance: Clearance) -> Option<Free> {
        let (kept, zones) = (self.plan.len(), self.reserved.len());
        // A ship lies with its nose away from the living quarter: never across the far end of
        // the docks, never sideways at the centre's level, where it would close the living side.
        let (c, hall) = (self.joint(at).0, self.plan[0].rect);
        let level = match self.living_side {
            Side::North | Side::South => {
                matches!(c.side, Side::West | Side::East) && c.y >= hall.y && c.y <= hall.y + hall.h
            }
            Side::West | Side::East => {
                matches!(c.side, Side::North | Side::South)
                    && c.x >= hall.x
                    && c.x <= hall.x + hall.w
            }
        };
        if c.side == self.living_side.opposite() || level {
            return None;
        }
        let (recipe, modules) = (self.recipe, self.modules);
        let mut free = vec![at];
        'functions: for function in functions {
            for at in self.draws.shuffled(free) {
                if let Some(new) = self.attach(at, &recipe.candidates(function, modules), false) {
                    free = self.free(new);
                    continue 'functions;
                }
            }
            self.undo(kept, zones);
            return None;
        }
        // The clearance holds none but the modules of this dock, and meets no other clearance.
        let zone = self.zone(clearance);
        let others = self.plan[..kept].iter().map(|placed| &placed.rect);
        let Some(zone) = zone.filter(|zone| {
            self.on_side(Quarter::Docks, zone)
                && !others
                    .chain(&self.reserved)
                    .any(|taken| taken.overlaps(zone))
        }) else {
            self.undo(kept, zones);
            return None;
        };
        self.reserved.push(zone);
        let entry = self.plan[kept]
            .joints
            .iter()
            .position(|(_, peer)| *peer == Some(at.0))?;
        Some((kept, entry))
    }

    /// The clearance of the module placed last, the end of a dock.
    fn zone(&self, clearance: Clearance) -> Option<Rect> {
        let end = self.plan.len().checked_sub(1)?;
        let (entry, _) = self.plan[end]
            .joints
            .iter()
            .find(|(_, peer)| peer.is_some())?;
        let Clearance {
            width,
            back,
            forward,
            far_end,
        } = clearance;
        let size = self.plan[end].rect;
        let (mut at_x, mut at_y) = (entry.x, entry.y);
        if far_end {
            match entry.side {
                Side::North => at_y += size.h,
                Side::South => at_y -= size.h,
                Side::West => at_x += size.w,
                Side::East => at_x -= size.w,
            }
        }
        let (deep, half) = (back + forward, width / 2);
        let (x, y, w, h) = match entry.side {
            Side::North => (at_x - half, at_y - back, width, deep),
            Side::South => (at_x - half, at_y - forward, width, deep),
            Side::West => (at_x - back, at_y - half, deep, width),
            Side::East => (at_x - forward, at_y - half, deep, width),
        };
        Some(Rect { x, y, w, h })
    }

    /// Hangs `element` on `at`, with the draws from `draws`; the module and its exits: straight
    /// on first, then sideways.
    fn step(&mut self, at: Free, element: &Module, draws: u64) -> Option<(usize, Vec<Free>)> {
        self.draws.next = draws;
        let side = self.joint(at).0.side;
        let new = self.attach(at, &[element], true)?;
        let free = self.free(new);
        let exits = free
            .iter()
            .filter(|end| self.joint(**end).0.side == side)
            .chain(free.iter().filter(|end| {
                let other = self.joint(**end).0.side;
                other != side && other != side.opposite()
            }))
            .copied()
            .collect();
        Some((new, exits))
    }

    /// Corridor modules from `opening`, each on the exit of the one before that its step names
    /// and with its own draws; the connectors of the last one.
    fn corridor(&mut self, opening: Free, chain: &[Step], draws: &[u64]) -> Option<Vec<Free>> {
        let mut last = None;
        let mut exits = vec![opening];
        for (&(element, exit), &draw) in chain.iter().zip(draws) {
            let (new, next) = self.step(*exits.get(exit)?, element, draw)?;
            exits = next;
            last = Some(new);
        }
        Some(last.map_or(vec![opening], |new| self.free(new)))
    }

    /// Puts a dock or a room on `at`; the connector of its door.
    fn put(&mut self, at: Free, payload: Payload) -> Option<Free> {
        // Docks and rooms leave a corridor sideways: the ships lie along it, and the
        // rooms line it without closing its ends, so the quarter can still grow.
        let placed = &self.plan[at.0];
        let side = self.joint(at).0.side;
        let along = matches!(side, Side::East | Side::West) == (placed.rect.w > placed.rect.h);
        if placed.function != self.recipe.segment || along {
            return None;
        }
        match payload {
            Payload::Berth(functions, clearance) => self.berth(at, functions, clearance),
            Payload::Room(function) => {
                let (recipe, modules) = (self.recipe, self.modules);
                let new = self.attach(at, &recipe.candidates(function, modules), false)?;
                let door = self.plan[new]
                    .joints
                    .iter()
                    .position(|(_, peer)| *peer == Some(at.0))?;
                Some((new, door))
            }
        }
    }

    /// The score of a door `out` from the opening whose walks are `walks`; none when it is out
    /// of reach.
    fn judge(&self, aim: Aim, out: i64, walks: &[Vec<i64>]) -> Option<i64> {
        let hall = out.checked_add(walks[0].iter().copied().min()?)?;
        let worst = |airlocks: &[Free]| {
            airlocks
                .iter()
                .map(|&(m, j)| out.saturating_add(walks[m][j]))
                .max()
        };
        match aim {
            Aim::Hall => Some(hall),
            Aim::Airlocks(airlocks) => worst(airlocks),
            Aim::Edge(cap) => (worst(&self.airlocks).unwrap_or(0) <= cap).then_some(-hall),
        }
    }

    /// Adds a dock or a room to a quarter where it scores best. The draw only breaks ties.
    fn grow_to(
        &mut self,
        quarter: Quarter,
        on_hall: bool,
        payload: Payload,
        aim: Aim,
    ) -> Option<Free> {
        let best = self
            .options(quarter, on_hall, payload, aim, 1)
            .into_iter()
            .next()?;
        self.build(&best, payload)
    }

    /// The `keep` best growths of a quarter, best first, each to its own door: on an opening, or
    /// at the end of one or two corridor modules from it.
    fn options(
        &mut self,
        quarter: Quarter,
        on_hall: bool,
        payload: Payload,
        aim: Aim,
        keep: usize,
    ) -> Vec<Candidate<'a>> {
        // A door is never nearer than the opening it hangs from.
        let floor = match aim {
            Aim::Hall => Some(self.walks_from_hall()),
            Aim::Airlocks(airlocks) => Some(self.walks_from_airlocks(airlocks)),
            Aim::Edge(_) => None,
        };
        let mut open = self.draws.shuffled(self.openings(quarter, true));
        if let Some(floor) = &floor {
            open.sort_by_key(|&(m, j)| floor[m][j]);
        }
        let (recipe, modules) = (self.recipe, self.modules);
        let elements: Vec<&Module> = [&recipe.segment, &recipe.node]
            .into_iter()
            .flat_map(|function| recipe.candidates(function, modules))
            .collect();
        // Straight runs of the longest segment reach farther openings: a new pier, a new street.
        let longest = recipe
            .candidates(&recipe.segment, modules)
            .into_iter()
            .max_by_key(|module| module.width * module.height);
        let search = Search {
            on_hall,
            payload,
            aim,
            keep,
            elements: if quarter == Quarter::Docks {
                // A pier runs straight: the ships lie along it, on both faces.
                elements
                    .into_iter()
                    .filter(|e| e.function == recipe.segment)
                    .collect()
            } else {
                elements
            },
            longest,
            straight_only: quarter == Quarter::Docks,
        };
        let mut found: Vec<Candidate> = Vec::new();
        for opening in open {
            let least = floor.as_ref().map_or(i64::MIN, |f| f[opening.0][opening.1]);
            if found.len() >= keep && found.last().is_some_and(|last| least >= last.score) {
                break;
            }
            // A growth meets the plan at its opening alone: the walks from a door are the walk
            // to the opening and the walks from there.
            let walks = distances(&self.plan, &[opening]);
            // A door far out is never nearer the airlocks than its opening.
            if let Aim::Edge(cap) = aim
                && self.airlocks.iter().any(|&(m, j)| walks[m][j] > cap)
            {
                continue;
            }
            let mut chain = Vec::new();
            let mut step_draws = Vec::new();
            let exits = vec![opening];
            self.explore(
                &search,
                opening,
                &walks,
                &mut chain,
                &mut step_draws,
                exits,
                &mut found,
            );
        }
        let reached = self.draws.next;
        for candidate in &mut found {
            candidate.reached = reached;
        }
        found
    }

    /// The growths at the end of `chain`, then those of every longer chain from it: straight
    /// runs of the longest segment, then at most two other corridor modules.
    #[allow(clippy::too_many_arguments)]
    fn explore(
        &mut self,
        search: &Search<'a, '_>,
        opening: Free,
        walks: &[Vec<i64>],
        chain: &mut Vec<Step<'a>>,
        step_draws: &mut Vec<u64>,
        exits: Vec<Free>,
        found: &mut Vec<Candidate<'a>>,
    ) {
        let (len, zones) = (self.plan.len(), self.reserved.len());
        let start = len - chain.len();
        // A door hangs beyond the last module: its walk is never shorter than that module's.
        if !chain.is_empty()
            && found.len() >= search.keep
            && let Some(last) = found.last()
            && let Some(bound) = self.bound(search.aim, opening, start, walks)
            && bound >= last.score
        {
            return;
        }
        if !(chain.is_empty() && opening.0 == 0 && !search.on_hall) {
            let ends = if chain.is_empty() {
                vec![opening]
            } else {
                self.free(len - 1)
            };
            for (end, at) in ends.into_iter().enumerate() {
                let payload_draws = self.draws.next;
                if let Some(door) = self.put(at, search.payload)
                    && let Some(out) = walk_out(&self.plan, door, opening, start)
                {
                    let (c, _) = self.joint(door);
                    if let Some(score) = self.judge(search.aim, out, walks) {
                        let candidate = Candidate {
                            score,
                            door: (c.x, c.y),
                            reached: 0,
                            opening,
                            elements: chain.clone(),
                            step_draws: step_draws.clone(),
                            end,
                            payload_draws,
                        };
                        match found.iter().position(|f| f.door == candidate.door) {
                            Some(same) if found[same].score <= score => {}
                            Some(same) => found[same] = candidate,
                            None => found.push(candidate),
                        }
                        found.sort_by_key(|f| f.score);
                        found.truncate(search.keep);
                    }
                }
                self.undo(len, zones);
            }
        }
        // Every module but the last two is a step of the straight run.
        let in_run = |step: &Step| {
            search
                .longest
                .is_some_and(|longest| std::ptr::eq(step.0, longest) && step.1 == 0)
        };
        let room = chain.len() < RUN + 2
            && chain.len() <= 1 + chain.iter().take_while(|step| in_run(step)).count();
        if !room {
            return;
        }
        for &element in &search.elements {
            for exit in 0..3 {
                if exit != 0 && (chain.is_empty() || search.straight_only) {
                    continue;
                }
                let Some(&at) = exits.get(exit) else {
                    continue;
                };
                let draws = self.draws.next;
                if let Some((_, next)) = self.step(at, element, draws) {
                    chain.push((element, exit));
                    step_draws.push(draws);
                    self.explore(search, opening, walks, chain, step_draws, next, found);
                    chain.pop();
                    step_draws.pop();
                }
                self.undo(len, zones);
            }
        }
    }

    /// The least score of a door beyond the last module of a chain from `opening` whose first
    /// module is `start`; none when the aim prefers doors far out.
    fn bound(&self, aim: Aim, opening: Free, start: usize, walks: &[Vec<i64>]) -> Option<i64> {
        if matches!(aim, Aim::Edge(_)) {
            return None;
        }
        let last = self.plan.len() - 1;
        let entry = if last == start { opening.0 } else { last - 1 };
        let joint = self.plan[last]
            .joints
            .iter()
            .position(|(_, peer)| *peer == Some(entry))?;
        let out = walk_out(&self.plan, (last, joint), opening, start)?;
        self.judge(aim, out, walks)
    }

    /// Builds a growth found by `options` again, with the same draws.
    fn build(&mut self, best: &Candidate, payload: Payload) -> Option<Free> {
        let ends = self.corridor(best.opening, &best.elements, &best.step_draws)?;
        self.draws.next = best.payload_draws;
        let door = self.put(*ends.get(best.end)?, payload)?;
        self.draws.next = best.reached;
        Some(door)
    }

    /// The places shared by a block of docks, nearest the farthest of its airlocks.
    fn block(&mut self, airlocks: &[Free]) -> Option<()> {
        for function in &self.recipe.per_block {
            let payload = Payload::Room(function);
            self.grow_to(Quarter::Docks, false, payload, Aim::Airlocks(airlocks))?;
        }
        Some(())
    }

    /// The control offices on the free sides of the node, so that they open onto the node
    /// itself, in the order that puts the most of them there; on the living quarter, nearest
    /// the node, those for which no side is left.
    fn offices(&mut self, functions: &[&str]) -> Option<()> {
        let mut orders = vec![functions.to_vec()];
        orders.push(functions.iter().rev().copied().collect());
        let mut best: Option<(usize, Builder<'a>, Vec<&str>)> = None;
        for order in orders {
            let mut trial = self.clone();
            let left: Vec<&str> = order
                .into_iter()
                .filter(|function| !trial.on_node(function))
                .collect();
            if best.as_ref().is_none_or(|(most, _, _)| left.len() < *most) {
                best = Some((left.len(), trial, left));
            }
        }
        let (_, builder, left) = best?;
        *self = builder;
        for function in left {
            self.place(function, None)?;
        }
        Some(())
    }

    /// Puts `function` on a free side of the node; whether it fitted.
    fn on_node(&mut self, function: &str) -> bool {
        let (recipe, modules) = (self.recipe, self.modules);
        let candidates = recipe.candidates(function, modules);
        let sides = self.free(0);
        let sides = self.draws.shuffled(sides);
        sides
            .into_iter()
            .any(|at| self.attach(at, &candidates, false).is_some())
    }

    /// One place of the living quarter: nearest the hall, or else, for `edge`, the farthest
    /// from the hall that every airlock reaches within that distance.
    fn place(&mut self, function: &str, edge: Option<i64>) -> Option<()> {
        let aim = edge.map_or(Aim::Hall, Aim::Edge);
        self.grow_to(Quarter::Living, true, Payload::Room(function), aim)?;
        Some(())
    }

    /// The free connector of `module` facing `side`, if any.
    fn exit(&self, module: usize, side: Side) -> Option<Free> {
        self.free(module)
            .into_iter()
            .find(|at| self.joint(*at).0.side == side)
    }

    /// `module` after `turn` quarter turns, from the turns made once for all if it is one of
    /// `modules`.
    fn rotation(&self, module: &Module, turn: u64) -> Cow<'a, Module> {
        match self.modules.iter().position(|m| std::ptr::eq(m, module)) {
            Some(i) => Cow::Borrowed(&self.rotations[i][(turn % 4) as usize]),
            None => Cow::Owned(module.turned(turn)),
        }
    }

    /// Puts `module` on the free connector `at`, in `quarter`, turned so that it enters by a
    /// connector across from `at` that `fits` accepts, without covering anything; its index.
    fn hang(
        &mut self,
        at: Free,
        module: &Module,
        quarter: Quarter,
        fits: impl Fn(&Module, usize) -> bool,
    ) -> Option<usize> {
        let (from, _) = self.joint(at);
        for turn in 0..4 {
            let turned = self.rotation(module, turn);
            for (index, c) in turned.connectors.iter().enumerate() {
                if c.side != from.side.opposite() || !fits(&turned, index) {
                    continue;
                }
                let rect = Rect {
                    x: from.x - c.x,
                    y: from.y - c.y,
                    w: turned.width,
                    h: turned.height,
                };
                let taken = self.plan.iter().map(|placed| &placed.rect);
                if taken
                    .chain(&self.reserved)
                    .any(|taken| taken.overlaps(&rect))
                {
                    continue;
                }
                let new = self.plan.len();
                let joints = turned
                    .connectors
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let moved = Connector {
                            x: rect.x + c.x,
                            y: rect.y + c.y,
                            side: c.side,
                        };
                        (moved, (i == index).then_some(at.0))
                    })
                    .collect();
                self.plan[at.0].joints[at.1].1 = Some(new);
                self.plan.push(Placed {
                    function: turned.function.clone(),
                    dock_number: None,
                    module: turned.name.clone(),
                    turns: turn,
                    rect,
                    joints,
                    places: Vec::new(),
                    quarter,
                });
                return Some(new);
            }
        }
        None
    }

    /// Joins the two quarters a second time, before anything else is placed, so that no dock
    /// can close the way: the first stretch of the living street, the root of the pier with a
    /// second node, and from that node a corridor round to the street that never meets the
    /// first node. Closed in normal times, it is the way out when the node is lost. Of the
    /// loops the segments allow, the most compact.
    fn emergency(&mut self) -> Option<()> {
        let recipe = self.recipe;
        let segments = recipe.candidates(&recipe.segment, self.modules);
        let node = *recipe.candidates(&recipe.node, self.modules).first()?;
        let (living, back) = (self.living_side, self.living_side.opposite());
        let lateral = living.turned(if self.draws.below(2) == 0 { 1 } else { 3 });
        let along = |side: Side| move |m: &Module, _: usize| lies_along(m, side);
        let across = |m: &Module, _: usize| lies_along(m, lateral);
        let mut best: Option<(i64, Builder<'a>)> = None;
        for first in &segments {
            let mut a = self.clone();
            let front = a.exit(0, living)?;
            let Some(street) = a.hang(front, first, Quarter::Living, across) else {
                continue;
            };
            for root in &segments {
                let mut b = a.clone();
                let Some(root) = b
                    .exit(0, back)
                    .and_then(|at| b.hang(at, root, Quarter::Docks, along(back)))
                else {
                    continue;
                };
                let Some(pier) = b
                    .exit(root, back)
                    .and_then(|at| b.hang(at, node, Quarter::Docks, |_, _| true))
                else {
                    continue;
                };
                for side_run in std::iter::once(None).chain(segments.iter().map(Some)) {
                    let mut c = b.clone();
                    let mut at = c.exit(pier, lateral);
                    if let Some(side_run) = side_run {
                        at = at
                            .and_then(|at| c.hang(at, side_run, Quarter::Emergency, along(lateral)))
                            .and_then(|m| c.exit(m, lateral));
                    }
                    let Some(corner) =
                        at.and_then(|at| c.hang(at, node, Quarter::Emergency, |_, _| true))
                    else {
                        continue;
                    };
                    for down in &segments {
                        let mut d = c.clone();
                        let end = d
                            .exit(corner, living)
                            .and_then(|at| d.hang(at, down, Quarter::Emergency, along(living)))
                            .and_then(|m| d.exit(m, living));
                        let Some(done) =
                            end.and_then(|end| d.meet(street, lateral, end, &segments, 2))
                        else {
                            continue;
                        };
                        let span = done.span();
                        if best.as_ref().is_none_or(|(found, _)| span < *found) {
                            best = Some((span, done));
                        }
                    }
                }
            }
        }
        *self = best?.1;
        Some(())
    }

    /// The street continued from `module` towards `lateral` by at most `depth` segments, until
    /// one of them opens on the connector `end` of the emergency corridor, joined to it.
    fn meet(
        &self,
        module: usize,
        lateral: Side,
        end: Free,
        segments: &[&Module],
        depth: usize,
    ) -> Option<Self> {
        let target = self.joint(end).0;
        let at = self.exit(module, lateral)?;
        for segment in segments {
            let mut next = self.clone();
            let along = |m: &Module, _: usize| lies_along(m, lateral);
            let Some(new) = next.hang(at, segment, Quarter::Living, along) else {
                continue;
            };
            let facing = next.free(new).into_iter().find(|j| {
                let c = next.joint(*j).0;
                c.side == target.side.opposite() && (c.x, c.y) == (target.x, target.y)
            });
            if let Some(joint) = facing {
                next.plan[new].joints[joint.1].1 = Some(end.0);
                next.plan[end.0].joints[end.1].1 = Some(new);
                return Some(next);
            }
            if depth > 1
                && let Some(done) = next.meet(new, lateral, end, segments, depth - 1)
            {
                return Some(done);
            }
        }
        None
    }

    /// The area of the rectangle that holds the whole plan.
    fn span(&self) -> i64 {
        let rects = self.plan.iter().map(|p| p.rect);
        let (x0, y0) = rects
            .clone()
            .fold((i64::MAX, i64::MAX), |(x, y), r| (x.min(r.x), y.min(r.y)));
        let (x1, y1) = rects.fold((i64::MIN, i64::MIN), |(x, y), r| {
            (x.max(r.x + r.w), y.max(r.y + r.h))
        });
        (x1 - x0) * (y1 - y0)
    }

    /// Removes the corridors that lead nowhere, until none is left.
    fn prune(&mut self) {
        loop {
            let dead = (1..self.plan.len()).find(|module| {
                let placed = &self.plan[*module];
                self.recipe.is_circulation(&placed.function)
                    && placed.joints.iter().filter(|(_, p)| p.is_some()).count() <= 1
            });
            let Some(dead) = dead else {
                return;
            };
            self.plan.remove(dead);
            for placed in &mut self.plan {
                for (_, peer) in &mut placed.joints {
                    *peer = match *peer {
                        Some(p) if p == dead => None,
                        Some(p) if p > dead => Some(p - 1),
                        other => other,
                    };
                }
            }
        }
    }
}

/// Whether the segment `m` runs towards `side`, with a connector at that end.
fn lies_along(m: &Module, side: Side) -> bool {
    let long = match side {
        Side::North | Side::South => m.height > m.width,
        Side::East | Side::West => m.width > m.height,
    };
    long && m.connectors.iter().any(|c| c.side == side)
}

/// The places of one port besides its docks and the hall.
struct Wanted<'a> {
    /// The control offices, on the free sides of the node, in this order.
    offices: Vec<&'a str>,
    /// Nearest the hall, in this order.
    near: Vec<&'a str>,
    /// At the edge of the living quarter: the authority of the kind.
    edge: Vec<&'a str>,
}

/// What a base asks of the recipe. The pool is drawn once, so that a new attempt keeps it.
fn wanted<'a>(base: &Settlement, recipe: &'a Recipe, mut draws: Draws) -> Wanted<'a> {
    let population = base.population.max(0) as u64;
    let edge: Vec<&str> = match recipe.per_kind.get(&base.kind) {
        Some(authority) if base.under_state => authority.iter().map(String::as_str).collect(),
        _ => Vec::new(),
    };
    // Whoever enters meets the control offices first, on the node: the harbour master, then
    // the police and the counter; the node keeps two sides for the quarters.
    let mut offices: Vec<&str> = recipe.control.iter().map(String::as_str).collect();
    if !edge.is_empty() {
        offices.push(&recipe.police_reception);
    }
    if base.authority.is_some() {
        offices.push(&recipe.counter);
    }
    let mut near = offices.split_off(offices.len().min(2));
    near.extend(recipe.per_port.iter().map(String::as_str));
    near.extend(recipe.core.iter().map(String::as_str));
    for (function, slice) in &recipe.per_inhabitants {
        let count = population.div_ceil(*slice);
        near.extend((0..count).map(|_| function.as_str()));
    }
    let pool = draws.shuffled(recipe.pool.iter().map(String::as_str).collect());
    near.extend(pool.into_iter().take(recipe.pool_size(population)));
    Wanted {
        offices,
        near,
        edge,
    }
}

/// One attempt; `None` when the drawn growth does not fit.
/// One dock to place: its number, and the clearance its ships need.
type Berth = (usize, Clearance);

/// How many of the longest segments a growth may run straight before its last two modules.
const RUN: usize = 3;
/// How many alternative places of a dock are tried when the docks after it find none.
const BRANCHES: usize = 3;
/// How many docks may be placed again, in all, before an attempt gives up.
const RETRIES: usize = 64;

/// The docks of `berths` from the `rank`-th on, each nearest the hall that still lets the next
/// ones be placed, with the places of each block.
fn docks_from<'a>(
    builder: Builder<'a>,
    berths: &[Berth],
    rank: usize,
    functions: &[String],
    budget: &mut usize,
) -> Option<Builder<'a>> {
    let Some(&(number, clearance)) = berths.get(rank) else {
        return Some(builder);
    };
    let recipe = builder.recipe;
    let per_block = recipe.docks_per_block.max(1) as usize;
    let payload = Payload::Berth(functions, clearance);
    let mut probe = builder.clone();
    let options = probe.options(Quarter::Docks, false, payload, Aim::Hall, BRANCHES);
    for (tried, option) in options.iter().enumerate() {
        if tried > 0 {
            if *budget == 0 {
                return None;
            }
            *budget -= 1;
        }
        let mut next = probe.clone();
        next.draws.next = probe.draws.next;
        let Some(airlock) = next.build(option, payload) else {
            continue;
        };
        next.plan.last_mut()?.dock_number = Some(number as u32 + 1);
        next.airlocks.push(airlock);
        if (rank + 1).is_multiple_of(per_block) || rank + 1 == berths.len() {
            let start = rank / per_block * per_block;
            let airlocks = next.airlocks[start..].to_vec();
            if next.block(&airlocks).is_none() {
                continue;
            }
        }
        if let Some(done) = docks_from(next, berths, rank + 1, functions, budget) {
            return Some(done);
        }
    }
    None
}

fn grow(
    mut builder: Builder,
    wanted: &Wanted,
    docks: u64,
    on_ground: bool,
    capacities: &[[u64; 2]],
) -> Option<Port> {
    let recipe = builder.recipe;
    builder.centre()?;
    builder.emergency()?;
    builder.offices(&wanted.offices)?;
    let (functions, clearance) = if on_ground {
        (&recipe.berth, recipe.clearance)
    } else {
        let clearance = Clearance {
            far_end: true,
            ..recipe.clearance
        };
        (&recipe.orbit_berth, clearance)
    };
    // The largest ships first, while the quarter is still open.
    let mut order: Vec<usize> = (0..docks as usize).collect();
    order.sort_by_key(|dock| (Reverse(capacities.get(*dock).copied()), *dock));
    let berths: Vec<Berth> = order
        .into_iter()
        .map(|dock| {
            let clearance = capacities
                .get(dock)
                .map(|size| Clearance {
                    width: clearance.width.max((size[1] as i64 + 3) * 1_000),
                    back: clearance.back,
                    forward: clearance.forward.max((size[0] as i64 + 2) * 1_000),
                    far_end: true,
                })
                .unwrap_or(clearance);
            (dock, clearance)
        })
        .collect();
    let mut budget = RETRIES;
    let mut builder = docks_from(builder, &berths, 0, functions, &mut budget)?;
    let (_, place_cap, _) = recipe.caps_for(docks);
    for function in &wanted.near {
        builder.place(function, None)?;
    }
    for function in &wanted.edge {
        builder.place(function, Some(place_cap))?;
    }
    builder.prune();
    Some(Port {
        modules: builder.plan,
    })
}

/// The airlock connectors of the docks: those of the first module of a berth on a corridor.
fn airlocks(port: &Port, recipe: &Recipe) -> Vec<Free> {
    let first = [recipe.berth.first(), recipe.orbit_berth.first()];
    port.modules
        .iter()
        .enumerate()
        .filter(|(_, m)| first.contains(&Some(&m.function)))
        .filter_map(|(module, m)| {
            let joint = m.joints.iter().position(|(_, peer)| {
                peer.is_some_and(|p| recipe.is_circulation(&port.modules[p].function))
            })?;
            Some((module, joint))
        })
        .collect()
}

/// The validators: one berth per dock, no overlap, every module reachable, quarters joined by the
/// hall alone, small circulations, and the walking caps.
fn valid(port: &Port, recipe: &Recipe, docks: u64) -> bool {
    let modules = &port.modules;
    let berths = modules.iter().filter(|m| m.dock_number.is_some()).count();
    let apart = modules.iter().enumerate().all(|(i, one)| {
        modules[..i]
            .iter()
            .all(|other| !one.rect.overlaps(&other.rect))
    });
    let mut reached = vec![false; modules.len()];
    let mut next = vec![0];
    while let Some(at) = next.pop() {
        if !std::mem::replace(&mut reached[at], true) {
            next.extend(modules[at].joints.iter().filter_map(|(_, peer)| *peer));
        }
    }
    let joined = modules.iter().enumerate().all(|(i, one)| {
        one.joints.iter().filter_map(|(_, p)| *p).all(|p| {
            let link = [one.quarter, modules[p].quarter].contains(&Quarter::Emergency);
            i == 0 || p == 0 || link || modules[p].quarter == one.quarter
        })
    });
    let has = |quarter| modules.iter().any(|m| m.quarter == quarter);
    let linked = has(Quarter::Emergency) || !(has(Quarter::Living) && has(Quarter::Docks));
    let small = modules.iter().skip(1).all(|m| {
        !recipe.is_circulation(&m.function)
            || (m.rect.w * m.rect.h) as u64 <= recipe.circulation_max_m2 * 1_000_000
    });
    if berths as u64 != docks
        || !apart
        || !reached.into_iter().all(|r| r)
        || !joined
        || !linked
        || !small
    {
        return false;
    }
    let (to_hall, to_place, to_block) = recipe.caps_for(docks);
    let nearest = |d: &[Vec<i64>], module: usize| d[module].iter().copied().min();
    airlocks(port, recipe).into_iter().all(|airlock| {
        let d = port.distances(&[airlock]);
        let hall = nearest(&d, 0).is_some_and(|v| v <= to_hall);
        let places = modules.iter().enumerate().all(|(module, m)| {
            !matches!(recipe.role(&m.function), "service" | "authority")
                || nearest(&d, module).is_some_and(|v| v <= to_place)
        });
        let blocks = recipe.per_block.iter().all(|function| {
            modules
                .iter()
                .enumerate()
                .filter(|(_, m)| m.function == *function)
                .filter_map(|(module, _)| nearest(&d, module))
                .min()
                .is_some_and(|v| v <= to_block)
        });
        hall && places && blocks
    })
}

/// The plan of the port of an establishment under `root`, after at most the attempts of the recipe.
pub fn assemble(
    base: &Settlement,
    recipe: &Recipe,
    modules: &[Module],
    root: u64,
) -> Result<Port, Error> {
    assemble_with_capacities(base, recipe, modules, root, &[])
}

pub fn assemble_with_capacities(
    base: &Settlement,
    recipe: &Recipe,
    modules: &[Module],
    root: u64,
    capacities: &[[u64; 2]],
) -> Result<Port, Error> {
    let recipe = recipe.of(&base.kind);
    let docks = base.docks.and_then(|docks| u64::try_from(docks).ok());
    let (Some(docks), Ok(context)) = (docks, Context::new(ContextKind::Region, 0)) else {
        return refuse("places.no_port", &base.id);
    };
    if !capacities.is_empty() && capacities.len() != docks as usize {
        return refuse("places.dock_capacity_count", &base.id);
    }
    // Each attempt has its own range of draws; the range after the last one is for the pool.
    let draws = |range: u64| Draws {
        key: DrawKey {
            seed: root,
            entity: EntityId(fingerprint(&base.id)),
            context,
            local_tick: 0,
            draw_type: DrawType::PlaceLayout,
        },
        next: range << 16,
    };
    let wanted = wanted(base, recipe, draws(recipe.attempts));
    let rotations: Vec<[Module; 4]> = modules
        .iter()
        .map(|m| [0, 1, 2, 3].map(|turn| m.turned(turn)))
        .collect();
    for number in 0..recipe.attempts {
        let builder = Builder {
            recipe,
            modules,
            rotations: &rotations,
            plan: Vec::new(),
            reserved: Vec::new(),
            draws: draws(number),
            living_side: Side::North,
            airlocks: Vec::new(),
        };
        let grown = grow(builder, &wanted, docks, base.on_ground, capacities);
        if let Some(port) = grown
            && valid(&port, recipe, docks)
        {
            return Ok(port);
        }
    }
    refuse("places.no_port", &base.id)
}
