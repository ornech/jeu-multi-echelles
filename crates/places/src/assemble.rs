//! The assembly of one port (sections 3.3 and 4). On the ground: a centre, galleries with the
//! docks leaving two opposite sides of it, short concourses leaving the other two, and every place
//! on the centre or on a concourse, the nearest to the centre first. In orbit: a ring, drawn
//! unrolled, with the places on the centre and on two concourses that join at a seam, and a hub
//! holding the docks, reached by a lift. Every draw is a counter-based draw keyed by the
//! establishment alone, so another one never changes a plan.

use crate::recipe::Clearance;
use crate::{Connector, Error, Module, Recipe, Rect, Side, fingerprint, refuse};
use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};
use starting_world::settlements::Settlement;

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
}

/// The plan of one port; the centre is its first module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub modules: Vec<Placed>,
    /// For a station: how its ring closes and reaches its hub.
    pub ring: Option<Ring>,
    /// Services fitted as public counters inside the hall, rather than separate premises.
    pub hall_places: Vec<String>,
}

/// The ring of a station, drawn unrolled: leaving it at one end of the seam enters it at the
/// other. Its modules come before those of the hub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    /// The abscissae of the two ends, in millimetres.
    pub from: i64,
    pub to: i64,
    /// The lift of the ring and the room of the hub it leads to.
    pub lift: usize,
    pub hub: usize,
    /// The two connectors joined across the seam.
    seam: [Free; 2],
}

/// The room between the ring and the hub on the drawing, in millimetres; nobody walks it.
const HUB_GAP: i64 = 8_000;

impl Port {
    /// The sequence of joined functions, whatever the orientation of the plan:
    /// two ports of the same shape have the same text.
    pub fn shape(&self) -> String {
        let tree = |root: usize| {
            (0..4)
                .map(|turn| self.branch(root, None, turn))
                .min()
                .unwrap_or_default()
        };
        let hub = self
            .ring
            .as_ref()
            .map(|ring| format!("+{}", tree(ring.hub)));
        format!(
            "{}{}[{}]",
            tree(0),
            hub.unwrap_or_default(),
            self.hall_places.join(",")
        )
    }

    /// The text of the tree hanging from `at`; `turn` orients the centre.
    fn branch(&self, at: usize, from: Option<usize>, turn: u64) -> String {
        let module = &self.modules[at];
        let turn = match module.joints.iter().find(|(_, peer)| *peer == from) {
            // The joint it hangs from is brought to the north.
            Some((joint, _)) if from.is_some() => (4 - joint.side as u64) % 4,
            _ => turn,
        };
        let mut children: Vec<(Side, i64, i64, usize)> = module
            .joints
            .iter()
            .enumerate()
            .filter_map(|(index, (joint, peer))| {
                // The seam closes the ring: following it would go round for ever.
                let seam = self.ring.as_ref().map(|ring| ring.seam);
                if seam.is_some_and(|seam| seam.contains(&(at, index))) {
                    return None;
                }
                let peer = (*peer).filter(|peer| Some(*peer) != from)?;
                let (mut x, mut y) = (joint.x - module.rect.x, joint.y - module.rect.y);
                for _ in 0..turn {
                    (x, y) = (-y, x);
                }
                Some((joint.side.turned(turn), x, y, peer))
            })
            .collect();
        children.sort();
        let inner: Vec<String> = children
            .into_iter()
            .map(|(side, _, _, peer)| format!("{}{}", side as u8, self.branch(peer, Some(at), 0)))
            .collect();
        format!(
            "{}[{}]({})",
            module.function,
            module.places.join(","),
            inner.join(",")
        )
    }
}

/// The draws of one attempt for one base.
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

/// A free connector: (module, joint).
type Free = (usize, usize);

/// A gallery leaving the centre.
#[derive(Clone)]
struct Arm {
    heading: Side,
    /// The connector the next segment hangs from.
    tip: Free,
    sides: Vec<Free>,
    segments: usize,
}

struct Builder<'a> {
    modules: &'a [Module],
    plan: Vec<Placed>,
    /// The clearances of the docks already placed.
    reserved: Vec<Rect>,
    draws: Draws,
}

impl Builder<'_> {
    fn joint(&self, (module, joint): Free) -> (Connector, Option<usize>) {
        self.plan[module].joints[joint]
    }

    fn free(&self, module: usize) -> Vec<Free> {
        (0..self.plan[module].joints.len())
            .map(|joint| (module, joint))
            .filter(|at| self.joint(*at).1.is_none())
            .collect()
    }

    /// Starts the plan with a drawn module of `function`, turned as drawn.
    fn centre(&mut self, function: &str) -> Option<()> {
        let centres: Vec<&Module> = self
            .modules
            .iter()
            .filter(|m| m.function == function)
            .collect();
        let chosen = self.draws.below(centres.len());
        let turns = self.draws.below(4) as u64;
        let centre = centres.get(chosen)?.turned(turns);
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
        });
        Some(())
    }

    /// One gallery for each wing from the connectors `tips` of the centre, one on each side before
    /// a second one, each with its first segment, which reserves the way out.
    fn galleries(&mut self, tips: Vec<Free>, wings: usize, recipe: &Recipe) -> Option<Vec<Arm>> {
        if wings == 0 || wings > tips.len() {
            return None;
        }
        let starts = self.draws.shuffled(tips);
        let mut ranked: Vec<(usize, Free)> = starts
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let side = self.joint(*at).0.side;
                let before = starts[..i].iter();
                let rank = before.filter(|b| self.joint(**b).0.side == side).count();
                (rank, *at)
            })
            .collect();
        ranked.sort_by_key(|(rank, _)| *rank);
        let mut arms = Vec::new();
        for (_, tip) in ranked.into_iter().take(wings) {
            let mut arm = self.arm(tip);
            self.extend(&mut arm, &recipe.gallery)?;
            arms.push(arm);
        }
        Some(arms)
    }

    /// The docks of each wing along its own gallery, in number order from the centre outwards,
    /// alternately on one side and on the other, each as near the centre as its clearance allows.
    fn docks(
        &mut self,
        arms: Vec<Arm>,
        wings: &[Vec<usize>],
        berth: &[String],
        clearance: Clearance,
        gallery: &str,
        capacities: &[[u64; 2]],
    ) -> Option<()> {
        for (mut arm, wing) in arms.into_iter().zip(wings) {
            let first = if self.draws.below(2) == 0 { 1 } else { 3 };
            // A gallery grows by a segment at a time: this bound covers the widest stand of the
            // wing in front of every one of its docks.
            let largest = wing
                .iter()
                .filter_map(|dock| capacities.get(*dock))
                .map(|size| size[0].max(size[1]))
                .max()
                .unwrap_or(18);
            let longest = wing.len() * (largest as usize / 4 + 4) + 4;
            for (rank, dock) in wing.iter().enumerate() {
                let clearance = capacities
                    .get(*dock)
                    .map(|size| Clearance {
                        // The known hull replaces the generic stand: narrow hulls stand closer.
                        width: (size[1] as i64 + 3) * 1_000,
                        back: clearance.back,
                        forward: clearance.forward.max((size[0] as i64 + 2) * 1_000),
                        far_end: true,
                    })
                    .unwrap_or(clearance);
                let side = arm
                    .heading
                    .turned(if rank % 2 == 0 { first } else { 4 - first });
                loop {
                    let placed = arm.sides.clone().into_iter().any(|at| {
                        let (connector, peer) = self.joint(at);
                        peer.is_none()
                            && connector.side == side
                            && self.berth(at, berth, clearance).is_some()
                    });
                    if placed {
                        self.plan
                            .last_mut()
                            .expect("a berth has a terminal")
                            .dock_number = Some((dock + 1) as u32);
                        break;
                    }
                    if arm.segments >= longest {
                        return None;
                    }
                    self.extend(&mut arm, gallery)?;
                }
            }
        }
        Some(())
    }

    /// The places, in this order, on the centre or along the concourses, lengthened as needed.
    fn places(&mut self, places: Vec<&str>, lanes: &mut [Arm], concourse: &str) -> Option<()> {
        let longest = places.len() + lanes.len();
        for function in places {
            loop {
                if self.place(function, lanes) {
                    break;
                }
                let mut growable: Vec<usize> = self.draws.shuffled((0..lanes.len()).collect());
                growable.retain(|i| lanes[*i].segments < longest);
                growable.sort_by_key(|i| lanes[*i].segments);
                growable
                    .into_iter()
                    .find_map(|i| self.extend(&mut lanes[i], concourse))?;
            }
        }
        Some(())
    }

    /// The connector of one side of the centre nearest to its middle.
    fn middle(&self, side: Side) -> Option<Free> {
        let rect = self.plan[0].rect;
        self.free(0)
            .into_iter()
            .filter(|at| self.joint(*at).0.side == side)
            .min_by_key(|at| {
                let c = self.joint(*at).0;
                match side {
                    Side::North | Side::South => (2 * c.x - 2 * rect.x - rect.w).abs(),
                    Side::East | Side::West => (2 * c.y - 2 * rect.y - rect.h).abs(),
                }
            })
    }

    /// Lengthens the two concourses to the ends of what is drawn, then joins them: the ring.
    fn close(&mut self, west: &mut Arm, east: &mut Arm, concourse: &str) -> Option<(i64, i64)> {
        let from = self.plan.iter().map(|m| m.rect.x).min()?;
        let to = self.plan.iter().map(|m| m.rect.x + m.rect.w).max()?;
        while self.joint(west.tip).0.x > from {
            self.extend(west, concourse)?;
        }
        while self.joint(east.tip).0.x < to {
            self.extend(east, concourse)?;
        }
        let (start, end) = (self.joint(west.tip).0, self.joint(east.tip).0);
        if start.y != end.y {
            return None;
        }
        self.plan[west.tip.0].joints[west.tip.1].1 = Some(east.tip.0);
        self.plan[east.tip.0].joints[east.tip.1].1 = Some(west.tip.0);
        Some((start.x, end.x))
    }

    /// A gallery not yet started from a free connector.
    fn arm(&self, tip: Free) -> Arm {
        Arm {
            heading: self.joint(tip).0.side,
            tip,
            sides: Vec::new(),
            segments: 0,
        }
    }

    /// On each side of the centre, the connectors farthest from its middle.
    fn outer(&self) -> Vec<Free> {
        let rect = self.plan[0].rect;
        let offset = |at: Free| {
            let (c, _) = self.joint(at);
            match c.side {
                Side::North | Side::South => (2 * c.x - 2 * rect.x - rect.w).abs(),
                Side::East | Side::West => (2 * c.y - 2 * rect.y - rect.h).abs(),
            }
        };
        let free = self.free(0);
        free.iter()
            .copied()
            .filter(|at| {
                let side = self.joint(*at).0.side;
                free.iter()
                    .filter(|other| self.joint(**other).0.side == side)
                    .all(|other| offset(*other) <= offset(*at))
            })
            .collect()
    }

    /// Puts a place on the centre or on a concourse, as near the centre as it fits.
    fn place(&mut self, function: &str, lanes: &[Arm]) -> bool {
        let mut open = self.free(0);
        for lane in lanes {
            open.extend(
                lane.sides
                    .iter()
                    .copied()
                    .filter(|at| self.joint(*at).1.is_none()),
            );
        }
        let rect = self.plan[0].rect;
        let mut open = self.draws.shuffled(open);
        open.sort_by_key(|at| {
            let (c, _) = self.joint(*at);
            (2 * c.x - 2 * rect.x - rect.w).abs() + (2 * c.y - 2 * rect.y - rect.h).abs()
        });
        open.into_iter()
            .any(|at| self.attach(at, function, false).is_some())
    }

    /// Puts a module of `function` on a free connector without covering another one; `straight`
    /// requires a second connector continuing in the same direction, the module lengthwise.
    fn attach(&mut self, at: Free, function: &str, straight: bool) -> Option<usize> {
        self.attach_with(at, function, straight, false)
    }

    fn attach_with(
        &mut self,
        at: Free,
        function: &str,
        straight: bool,
        aligned: bool,
    ) -> Option<usize> {
        let (from, _) = self.joint(at);
        let mut options = Vec::new();
        for module in self.modules.iter().filter(|m| m.function == function) {
            for turn in 0..4 {
                let turned = module.turned(turn);
                for (index, c) in turned.connectors.iter().enumerate() {
                    let continues = turned
                        .connectors
                        .iter()
                        .enumerate()
                        .any(|(other, o)| other != index && o.side == from.side);
                    let (along, across) = match from.side {
                        Side::North | Side::South => (turned.height, turned.width),
                        Side::East | Side::West => (turned.width, turned.height),
                    };
                    let passes = !straight || (continues && along >= across);
                    if c.side == from.side.opposite() && passes {
                        options.push((turned.clone(), turn, index));
                    }
                }
            }
        }
        let mut options = self.draws.shuffled(options);
        if aligned {
            options.sort_by_key(|(module, _, index)| {
                let c = module.connectors[*index];
                match c.side {
                    Side::North | Side::South => {
                        (module.height > module.width, (2 * c.x - module.width).abs())
                    }
                    Side::East | Side::West => (
                        module.width > module.height,
                        (2 * c.y - module.height).abs(),
                    ),
                }
            });
        }
        for (module, turns, index) in options {
            let entry = module.connectors[index];
            let rect = Rect {
                x: from.x - entry.x,
                y: from.y - entry.y,
                w: module.width,
                h: module.height,
            };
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
                function: module.function,
                dock_number: None,
                module: module.name,
                turns,
                rect,
                joints,
                places: Vec::new(),
            });
            return Some(new);
        }
        None
    }

    /// Broad commercial courts border the hall directly. Shops share these frontages;
    /// no court is extended into a corridor when it fills up.
    fn compact_places(&mut self, recipe: &Recipe, wanted: &Wanted, sides: &[Side]) -> Option<()> {
        let compact = recipe.compact.as_ref()?;
        let mut courts = vec![0];
        let hall = self.plan[0].rect;
        let mut tips = self.draws.shuffled(self.free(0));
        tips.retain(|at| sides.contains(&self.joint(*at).0.side));
        tips.sort_by_key(|at| {
            let c = self.joint(*at).0;
            let offset = match c.side {
                Side::North | Side::South => (2 * c.x - hall.w).abs(),
                Side::East | Side::West => (2 * c.y - hall.h).abs(),
            };
            (offset, c.side)
        });
        // Keep the small sites to a single hall, and give larger ports several adjacent courts.
        let needed = compact.courts.get(&self.plan[0].module)?.1;
        for at in tips {
            if courts.len() > needed {
                break;
            }
            if let Some(new) = self.attach_with(at, &compact.plaza, false, true) {
                courts.push(new);
            }
        }
        if courts.len() == 1 && !wanted.shops.is_empty() {
            return None;
        }
        for (index, function) in wanted.shops.iter().enumerate() {
            let court = courts[1 + index % (courts.len() - 1)];
            self.plan[court].places.push((*function).to_owned());
        }
        let others = self.draws.shuffled(wanted.others.clone());
        let mut places: Vec<_> = wanted.public.iter().copied().chain(others).collect();
        // Fit the deepest and widest rooms before filling their neighbours with small shops.
        places.sort_by_key(|function| {
            std::cmp::Reverse(
                self.modules
                    .iter()
                    .filter(|m| m.function == *function)
                    .map(|m| m.width * m.height)
                    .max()
                    .unwrap_or(0),
            )
        });
        for function in places {
            let mut open: Vec<_> = courts.iter().flat_map(|id| self.free(*id)).collect();
            open = self.draws.shuffled(open);
            open.sort_by_key(|at| {
                let c = self.joint(*at).0;
                let authority = recipe.role(function) == "authority";
                let court_rank = if authority {
                    usize::from(at.0 != 0)
                } else {
                    usize::from(at.0 == 0)
                };
                (
                    court_rank,
                    (2 * c.x - hall.w).abs() + (2 * c.y - hall.h).abs(),
                )
            });
            if !open
                .into_iter()
                .any(|at| self.attach(at, function, false).is_some())
            {
                return None;
            }
        }
        Some(())
    }

    fn extend(&mut self, arm: &mut Arm, gallery: &str) -> Option<()> {
        let new = self.attach(arm.tip, gallery, true)?;
        let free = self.free(new);
        arm.tip = *free
            .iter()
            .find(|at| self.joint(**at).0.side == arm.heading)?;
        let across = [arm.heading.turned(1), arm.heading.turned(3)];
        arm.sides.extend(
            free.into_iter()
                .filter(|at| across.contains(&self.joint(*at).0.side)),
        );
        arm.segments += 1;
        Some(())
    }

    /// The modules of one dock from a side connector, all or none, with their clearance.
    fn berth(&mut self, at: Free, functions: &[String], clearance: Clearance) -> Option<()> {
        let kept = self.plan.clone();
        let mut free = vec![at];
        'functions: for function in functions {
            for at in self.draws.shuffled(free) {
                if let Some(new) = self.attach(at, function, false) {
                    free = self.free(new);
                    continue 'functions;
                }
            }
            self.plan = kept;
            return None;
        }
        // The clearance holds none but the modules of this dock, and meets no other clearance.
        let zone = self.zone(clearance)?;
        let others = self.plan[..kept.len()].iter().map(|placed| &placed.rect);
        if others
            .chain(&self.reserved)
            .any(|taken| taken.overlaps(&zone))
        {
            self.plan = kept;
            return None;
        }
        self.reserved.push(zone);
        Some(())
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
}

/// The places of one port besides its docks.
struct Wanted<'a> {
    /// Placed first, as near the centre as they can be.
    public: Vec<&'a str>,
    /// Placed in a drawn order.
    others: Vec<&'a str>,
    central: Vec<&'a str>,
    shops: Vec<&'a str>,
}

/// What a base asks of the recipe. The pool is drawn once, so that a new attempt keeps it.
fn wanted<'a>(base: &Settlement, recipe: &'a Recipe, mut draws: Draws, wings: u64) -> Wanted<'a> {
    let population = base.population.max(0) as u64;
    let mut public: Vec<&str> = recipe.per_port.iter().map(String::as_str).collect();
    if base.under_state
        && let Some(police) = recipe.per_kind.get(&base.kind)
    {
        public.extend(police.iter().map(String::as_str));
    }
    let mut others: Vec<&str> = recipe.core.iter().map(String::as_str).collect();
    if let Some(yards) = recipe.large_ports.get(&base.kind) {
        others.extend(yards.iter().map(String::as_str));
    }
    let pool = draws.shuffled(recipe.pool.iter().map(String::as_str).collect());
    others.extend(pool.into_iter().take(recipe.pool_size(population)));
    for _ in 0..wings {
        others.extend(recipe.per_wing.iter().map(String::as_str));
    }
    for (function, slice) in &recipe.per_inhabitants {
        let count = population.div_ceil(*slice);
        others.extend((0..count).map(|_| function.as_str()));
    }
    let mut central = Vec::new();
    let mut shops = Vec::new();
    if let Some(compact) = &recipe.compact {
        others.retain(|function| {
            if compact.central.iter().any(|name| name == function) {
                central.push(*function);
                false
            } else if compact.shops.iter().any(|name| name == function) {
                shops.push(*function);
                false
            } else {
                true
            }
        });
    }
    Wanted {
        public,
        others,
        central,
        shops,
    }
}

/// One attempt on the ground; `None` when the drawn shape does not fit.
fn ground(
    mut builder: Builder,
    recipe: &Recipe,
    wanted: &Wanted,
    wings: &[Vec<usize>],
    capacities: &[[u64; 2]],
) -> Option<Port> {
    builder.centre(&recipe.centre)?;

    // Two opposite sides of the centre are for the docks, the other two for the places.
    let docking = builder.draws.below(2);
    let (dock_side, place_side): (Vec<Free>, Vec<Free>) = builder
        .outer()
        .into_iter()
        .partition(|at| builder.joint(*at).0.side as usize % 2 == docking);
    let arms = builder.galleries(dock_side, wings.len(), recipe)?;
    if recipe.compact.is_some() {
        let sides = if docking == 0 {
            [Side::East, Side::West]
        } else {
            [Side::North, Side::South]
        };
        builder.compact_places(recipe, wanted, &sides)?;
        builder.docks(
            arms,
            wings,
            &recipe.berth,
            recipe.clearance,
            &recipe.gallery,
            capacities,
        )?;
        return Some(Port {
            modules: builder.plan,
            ring: None,
            hall_places: wanted
                .central
                .iter()
                .map(|name| (*name).to_owned())
                .collect(),
        });
    }
    let mut lanes = Vec::new();
    for tip in place_side {
        let mut lane = builder.arm(tip);
        builder.extend(&mut lane, &recipe.concourse)?;
        lanes.push(lane);
    }

    let others = builder.draws.shuffled(wanted.others.clone());
    let places = wanted.public.iter().copied().chain(others).collect();
    builder.places(places, &mut lanes, &recipe.concourse)?;
    let (berth, clearance) = (&recipe.berth, recipe.clearance);
    builder.docks(arms, wings, berth, clearance, &recipe.gallery, capacities)?;
    Some(Port {
        modules: builder.plan,
        ring: None,
        hall_places: wanted
            .central
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
    })
}

/// One attempt for a station: its ring, then its hub drawn above it.
fn orbit(
    mut builder: Builder,
    recipe: &Recipe,
    wanted: &Wanted,
    wings: &[Vec<usize>],
    capacities: &[[u64; 2]],
) -> Option<Port> {
    builder.centre(&recipe.centre)?;
    let tips = [builder.middle(Side::West)?, builder.middle(Side::East)?];
    let mut lanes = Vec::new();
    for tip in tips {
        let mut lane = builder.arm(tip);
        builder.extend(&mut lane, &recipe.concourse)?;
        lanes.push(lane);
    }
    if recipe.compact.is_some() {
        builder
            .free(0)
            .into_iter()
            .filter(|at| matches!(builder.joint(*at).0.side, Side::East | Side::West))
            .collect::<Vec<_>>()
            .into_iter()
            .find_map(|at| builder.attach(at, &recipe.lift, false))?;
        // Keep the two ring passages clear beyond their first segment, before shops occupy
        // the adjacent courts. These reservations are only for service placement.
        let reach: i64 = builder.modules.iter().map(|m| m.width.max(m.height)).sum();
        for lane in &lanes {
            let c = builder.joint(lane.tip).0;
            let width = builder.plan[lane.tip.0].rect.h;
            builder.reserved.push(Rect {
                x: if lane.heading == Side::West {
                    c.x - reach
                } else {
                    c.x
                },
                y: c.y - width / 2,
                w: reach,
                h: width,
            });
        }
        builder.compact_places(recipe, wanted, &[Side::North, Side::South])?;
        builder.reserved.clear();
    } else {
        let others = builder.draws.shuffled(wanted.others.clone());
        // The lift first, as near the centre as any place can be.
        let places = std::iter::once(recipe.lift.as_str())
            .chain(wanted.public.iter().copied())
            .chain(others)
            .collect();
        builder.places(places, &mut lanes, &recipe.concourse)?;
    }
    let [west, east] = &mut lanes[..] else {
        return None;
    };
    let (from, to) = builder.close(west, east, &recipe.concourse)?;
    let seam = [west.tip, east.tip];
    let lift = builder
        .plan
        .iter()
        .position(|m| m.function == recipe.lift)?;
    let mut modules = std::mem::take(&mut builder.plan);

    builder.centre(&recipe.hub)?;
    let tips = builder.free(0);
    let arms = builder.galleries(tips, wings.len(), recipe)?;
    let berth = &recipe.orbit_berth;
    let clearance = Clearance {
        far_end: true,
        ..recipe.clearance
    };
    builder.docks(arms, wings, berth, clearance, &recipe.gallery, capacities)?;

    // The hub goes above the ring, in its middle, on the metre grid.
    let hub = modules.len();
    let left = builder.plan.iter().map(|m| m.rect.x).min()?;
    let right = builder.plan.iter().map(|m| m.rect.x + m.rect.w).max()?;
    let bottom = builder.plan.iter().map(|m| m.rect.y + m.rect.h).max()?;
    let top = modules.iter().map(|m| m.rect.y).min()?;
    let dx = (from + (to - from - (right - left)) / 2 - left).div_euclid(1_000) * 1_000;
    let dy = top - HUB_GAP - bottom;
    modules.extend(builder.plan.into_iter().map(|mut module| {
        module.rect.x += dx;
        module.rect.y += dy;
        for (connector, peer) in &mut module.joints {
            connector.x += dx;
            connector.y += dy;
            *peer = peer.map(|peer| peer + hub);
        }
        module
    }));
    Some(Port {
        modules,
        hall_places: wanted
            .central
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
        ring: Some(Ring {
            from,
            to,
            lift,
            hub,
            seam,
        }),
    })
}

/// The validators: one berth per dock, no overlap, every module reachable, the lift included.
fn valid(port: &Port, recipe: &Recipe, docks: u64) -> bool {
    let pad = match port.ring {
        Some(_) => recipe.orbit_berth.last(),
        None => recipe.berth.last(),
    };
    let pads = port
        .modules
        .iter()
        .filter(|m| Some(&m.function) == pad)
        .count();
    let apart = port.modules.iter().enumerate().all(|(i, one)| {
        port.modules[..i]
            .iter()
            .all(|other| !one.rect.overlaps(&other.rect))
    });
    let mut reached = vec![false; port.modules.len()];
    let mut next = vec![0];
    while let Some(at) = next.pop() {
        if !std::mem::replace(&mut reached[at], true) {
            next.extend(port.modules[at].joints.iter().filter_map(|(_, peer)| *peer));
            if let Some(ring) = &port.ring
                && at == ring.lift
            {
                next.push(ring.hub);
            }
        }
    }
    pads as u64 == docks && apart && reached.into_iter().all(|r| r)
}

/// The plans that fit, compared before one is kept: more of them no longer shorten the galleries.
const COMPARED_PLANS: usize = 4;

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
    let wings = docks.div_ceil(recipe.berths_per_wing);
    let wanted = wanted(base, recipe, draws(recipe.attempts), wings);
    let selected;
    let modules = if let Some(compact) = &recipe.compact {
        let count =
            wanted.public.len() + wanted.others.len() + wanted.central.len() + wanted.shops.len();
        let hall = &compact
            .halls
            .iter()
            .find(|(limit, _)| count <= *limit)
            .unwrap_or_else(|| compact.halls.last().unwrap())
            .1;
        selected = modules
            .iter()
            .filter(|module| {
                if module.function == recipe.centre {
                    return module.name == *hall;
                }
                if module.function == compact.plaza {
                    return module.name == compact.courts[hall].0;
                }
                compact
                    .rooms
                    .get(&module.function)
                    .is_none_or(|name| *name == module.name)
            })
            .cloned()
            .collect::<Vec<_>>();
        selected.as_slice()
    } else {
        modules
    };
    let berths = berth_wings(docks as usize, recipe, capacities);
    // Of the first plans that fit, the one with the least gallery to walk along; the first on a tie.
    let mut best: Option<(usize, Port)> = None;
    let mut fitting = 0;
    for number in 0..recipe.attempts {
        let builder = Builder {
            modules,
            plan: Vec::new(),
            reserved: Vec::new(),
            draws: draws(number),
        };
        let attempt = if base.on_ground { ground } else { orbit };
        if let Some(port) = attempt(builder, recipe, &wanted, &berths, capacities)
            && valid(&port, recipe, docks)
        {
            let length = port
                .modules
                .iter()
                .filter(|module| module.function == recipe.gallery)
                .count();
            if best.as_ref().is_none_or(|(shortest, _)| length < *shortest) {
                best = Some((length, port));
            }
            fitting += 1;
            if fitting == COMPARED_PLANS {
                break;
            }
        }
    }
    best.map_or_else(|| refuse("places.no_port", &base.id), |(_, port)| Ok(port))
}

/// The docks of each gallery, by index in number order. The large carriers have a gallery of their
/// own and the others another one, on the opposite side of the centre; when all are of one group,
/// more docks than a wing holds are shared between the two.
fn berth_wings(docks: usize, recipe: &Recipe, capacities: &[[u64; 2]]) -> Vec<Vec<usize>> {
    let large = |dock: &usize| {
        capacities
            .get(*dock)
            .is_some_and(|size| recipe.large_from.is_some_and(|from| size[0] >= from))
    };
    let (large, small): (Vec<usize>, Vec<usize>) = (0..docks).partition(large);
    let mut wings: Vec<Vec<usize>> = [small, large]
        .into_iter()
        .filter(|group| !group.is_empty())
        .collect();
    if let [only] = wings.as_mut_slice()
        && only.len() as u64 > recipe.berths_per_wing
    {
        // An even number of docks for the first gallery, so that they face each other.
        let half = only.len().div_ceil(2).next_multiple_of(2);
        let rest = only.split_off(half);
        wings.push(rest);
    }
    wings
}
