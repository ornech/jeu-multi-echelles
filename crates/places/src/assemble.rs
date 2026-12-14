//! The assembly of one port (sections 3.3 and 4): a centre, galleries leaving it, docks on their
//! sides, the other places on the free connectors. Every draw is a counter-based draw keyed by
//! the base alone, so another base never changes a plan.

use crate::{Connector, Error, Module, Recipe, Rect, Side, fingerprint, refuse};
use kernel::{Context, ContextKind, DrawKey, DrawType, EntityId, bounded};
use starting_world::settlements::Settlement;

/// The overall shapes of a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skeleton {
    /// Docks on one side of the galleries.
    Comb,
    /// Docks on both sides.
    DoubleComb,
    /// Short galleries radiating from the centre.
    Star,
}

impl Skeleton {
    const ALL: [Skeleton; 3] = [Skeleton::Comb, Skeleton::DoubleComb, Skeleton::Star];

    pub fn key(self) -> &'static str {
        match self {
            Skeleton::Comb => "comb",
            Skeleton::DoubleComb => "double_comb",
            Skeleton::Star => "star",
        }
    }
}

/// A module in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub function: String,
    pub rect: Rect,
    /// Its connectors in the plan, each with the module it joins, if any.
    pub joints: Vec<(Connector, Option<usize>)>,
}

/// The plan of one port; the centre is its first module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub skeleton: Skeleton,
    pub modules: Vec<Placed>,
}

impl Port {
    /// The skeleton and the sequence of joined functions, whatever the orientation of the plan:
    /// two ports of the same shape have the same text.
    pub fn shape(&self) -> String {
        let centre = (0..4)
            .map(|turn| self.branch(0, None, turn))
            .min()
            .unwrap_or_default();
        format!("{}:{centre}", self.skeleton.key())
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
        let inner: Vec<String> = children
            .into_iter()
            .map(|(side, _, _, peer)| format!("{}{}", side as u8, self.branch(peer, Some(at), 0)))
            .collect();
        format!("{}({})", module.function, inner.join(","))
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

    /// Puts a module of `function` on a free connector without covering another one; `straight`
    /// requires a second connector continuing in the same direction, the module lengthwise.
    fn attach(&mut self, at: Free, function: &str, straight: bool) -> Option<usize> {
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
                        options.push((turned.clone(), index));
                    }
                }
            }
        }
        for (module, index) in self.draws.shuffled(options) {
            let entry = module.connectors[index];
            let rect = Rect {
                x: from.x - entry.x,
                y: from.y - entry.y,
                w: module.width,
                h: module.height,
            };
            if self.plan.iter().any(|placed| placed.rect.overlaps(&rect)) {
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
                rect,
                joints,
            });
            return Some(new);
        }
        None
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

    /// The modules of one dock from a side connector, all or none.
    fn berth(&mut self, at: Free, functions: &[String]) -> Option<()> {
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
        Some(())
    }
}

/// One attempt; `None` when the drawn shape does not fit.
fn attempt(
    base: &Settlement,
    recipe: &Recipe,
    modules: &[Module],
    draws: Draws,
    docks: u64,
) -> Option<Port> {
    let mut builder = Builder {
        modules,
        plan: Vec::new(),
        draws,
    };
    let skeleton = Skeleton::ALL[builder.draws.below(Skeleton::ALL.len())];
    let centres: Vec<&Module> = modules
        .iter()
        .filter(|m| m.function == recipe.centre)
        .collect();
    let chosen = builder.draws.below(centres.len());
    let centre = centres.get(chosen)?.turned(builder.draws.below(4) as u64);
    builder.plan.push(Placed {
        function: centre.function.clone(),
        rect: Rect {
            x: 0,
            y: 0,
            w: centre.width,
            h: centre.height,
        },
        joints: centre.connectors.iter().map(|c| (*c, None)).collect(),
    });
    for function in &recipe.per_port {
        let free = builder.free(0);
        builder
            .draws
            .shuffled(free)
            .into_iter()
            .find_map(|at| builder.attach(at, function, false))?;
    }

    let wings = docks.div_ceil(recipe.berths_per_wing);
    let free = builder.free(0);
    let mut starts = builder.draws.shuffled(free);
    let count = match skeleton {
        Skeleton::Star => starts.len().min(docks as usize),
        Skeleton::Comb | Skeleton::DoubleComb => wings as usize,
    };
    if count == 0 || count > starts.len() {
        return None;
    }
    starts.truncate(count);
    let mut arms: Vec<Arm> = starts
        .into_iter()
        .map(|tip| Arm {
            heading: builder.joint(tip).0.side,
            tip,
            sides: Vec::new(),
            segments: 0,
        })
        .collect();
    // The side of the docks of a comb, relative to the heading of each arm.
    let quarter = if builder.draws.below(2) == 0 { 1 } else { 3 };
    let services: usize = recipe.per_wing.len() * wings as usize;
    let longest = docks as usize + services + 4;
    for dock in 0..docks as usize {
        let arm = &mut arms[dock % count];
        loop {
            let open: Vec<Free> = arm
                .sides
                .iter()
                .copied()
                .filter(|at| builder.joint(*at).1.is_none())
                .filter(|at| {
                    skeleton != Skeleton::Comb
                        || builder.joint(*at).0.side == arm.heading.turned(quarter)
                })
                .collect();
            let placed = builder
                .draws
                .shuffled(open)
                .into_iter()
                .any(|at| builder.berth(at, &recipe.berth).is_some());
            if placed {
                break;
            }
            if arm.segments >= longest {
                return None;
            }
            builder.extend(arm, &recipe.gallery)?;
        }
    }

    let mut others: Vec<&str> = Vec::new();
    for _ in 0..wings {
        others.extend(recipe.per_wing.iter().map(String::as_str));
    }
    for (function, slice) in &recipe.per_inhabitants {
        let count = (base.population.max(0) as u64).div_ceil(*slice);
        others.extend((0..count).map(|_| function.as_str()));
    }
    for function in builder.draws.shuffled(others) {
        loop {
            let mut open = builder.free(0);
            for arm in &arms {
                open.extend(
                    arm.sides
                        .iter()
                        .copied()
                        .filter(|at| builder.joint(*at).1.is_none()),
                );
            }
            let placed = builder
                .draws
                .shuffled(open)
                .into_iter()
                .any(|at| builder.attach(at, function, false).is_some());
            if placed {
                break;
            }
            let growable: Vec<usize> = (0..arms.len())
                .filter(|i| arms[*i].segments < longest)
                .collect();
            let drawn = builder.draws.below(growable.len());
            let arm = *growable.get(drawn)?;
            builder.extend(&mut arms[arm], &recipe.gallery)?;
        }
    }
    Some(Port {
        skeleton,
        modules: builder.plan,
    })
}

/// The validators: one landing pad per dock, no overlap, every module reachable.
fn valid(port: &Port, recipe: &Recipe, docks: u64) -> bool {
    let pad = recipe.berth.last();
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
        }
    }
    pads as u64 == docks && apart && reached.into_iter().all(|r| r)
}

/// The plan of the port of a base under `root`, after at most the attempts of the recipe.
pub fn assemble(
    base: &Settlement,
    recipe: &Recipe,
    modules: &[Module],
    root: u64,
) -> Result<Port, Error> {
    let docks = base.docks.and_then(|docks| u64::try_from(docks).ok());
    let (Some(docks), Ok(context)) = (docks, Context::new(ContextKind::Region, 0)) else {
        return refuse("places.no_port", &base.id);
    };
    for number in 0..recipe.attempts {
        let draws = Draws {
            key: DrawKey {
                seed: root,
                entity: EntityId(fingerprint(&base.id)),
                context,
                local_tick: 0,
                draw_type: DrawType::PlaceLayout,
            },
            // Each attempt has its own range of draws.
            next: number << 16,
        };
        if let Some(port) = attempt(base, recipe, modules, draws, docks)
            && valid(&port, recipe, docks)
        {
            return Ok(port);
        }
    }
    refuse("places.no_port", &base.id)
}
