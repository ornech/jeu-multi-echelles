//! Vessels and crews of the starting world (`specs/noyau/genese-du-monde-de-depart.md`, section 3;
//! `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md`, points 5 to 8 and 12 to 15): the
//! class of each vessel, its crew, its place at a dock or holding, and the members of its crew.
//! Every draw is a counter-based draw; every computation is in integers.

use std::collections::BTreeMap;

use crate::catalogue::VesselClass;
use crate::{LoadError, draw, refuse};

/// The parameters of the class draw (`peuplement.toml`, `[tirage_des_classes]`).
pub(crate) struct ClassDraw {
    pub lightest_members: i64,
    pub heaviest_members: i64,
    pub width_in_ranks: i64,
}

/// The cap of some classes per state, navy included, and the classes kept for the states.
pub(crate) struct Cap {
    pub classes: Vec<String>,
    pub vessels: i64,
    pub reserved: Vec<String>,
}

/// What the starting world sets for all the fleets.
pub(crate) struct Rules<'a> {
    pub draw: &'a ClassDraw,
    pub cap: &'a Cap,
    /// The people aboard all the vessels.
    pub crew_total: i64,
    /// The docks occupied at the start.
    pub occupied: i64,
}

/// An organization that owns vessels.
pub(crate) struct Fleet {
    /// The id of the organization among the rows.
    pub owner: usize,
    /// Its code for the registrations of its vessels.
    pub prefix: String,
    /// The state it is, or belongs to; `None` for the others.
    pub state: Option<String>,
    pub members: i64,
    pub vessels: i64,
    pub classes: Vec<String>,
    pub professions: Vec<(String, i64)>,
    /// The establishment where its vessels are, at a dock or holding nearby.
    pub port: usize,
    /// The crew of each vessel when the whole organization is aboard it.
    pub fixed_crew: Option<i64>,
}

/// An establishment, as the fleets see it.
pub(crate) struct Port {
    pub docks: Option<i64>,
    /// Where the vessels of an establishment without dock hold.
    pub neighbour: Option<usize>,
}

/// A vessel of the starting world.
pub(crate) struct Vessel {
    pub fleet: usize,
    pub class: usize,
    /// The preset among those of its class.
    pub preset: usize,
    pub registration: String,
    pub crew: i64,
    /// The establishment it is at or holds near.
    pub place: usize,
    pub dock: Option<i64>,
}

/// A member of a crew.
pub(crate) struct Member {
    pub vessel: usize,
    pub name: String,
    pub profession: String,
}

const SCALE: i128 = 1_000_000_000;

/// log2 of `x`, times 2^32.
fn log2_q32(x: u64) -> i128 {
    let int = 63 - x.leading_zeros();
    let mut m = u128::from(x) << (62 - int);
    let mut fraction: i128 = 0;
    for bit in 1..=32 {
        m = (m * m) >> 62;
        if m >= 2 << 62 {
            m >>= 1;
            fraction |= 1 << (32 - bit);
        }
    }
    (i128::from(int) << 32) | fraction
}

/// exp(-x / SCALE), times SCALE.
fn exp_neg(x: i128) -> i128 {
    let unit: i128 = 1_000_000_000_000_000_000;
    let mut term = unit;
    let mut sum = unit;
    for k in 1..200 {
        term = term * x / (k * SCALE);
        if term == 0 {
            break;
        }
        sum += term;
    }
    unit * SCALE / sum
}

/// The centre of the curve, in ranks times SCALE, among `n` classes for `members` members.
fn centre(draw_params: &ClassDraw, n: usize, members: i64) -> i128 {
    let light = log2_q32(u64::try_from(draw_params.lightest_members.max(1)).unwrap_or(1));
    let heavy = log2_q32(u64::try_from(draw_params.heaviest_members.max(2)).unwrap_or(2));
    let own = log2_q32(u64::try_from(members.max(1)).unwrap_or(1));
    let span = (heavy - light).max(1);
    let position = (own - light).clamp(0, span);
    i128::try_from(n.saturating_sub(1)).unwrap_or(0) * SCALE * position / span
}

/// Draws the preset of a vessel among those of its class, each in proportion to its share; a
/// class with a single preset takes no draw (`specs/noyau/choix-du-prereglage.md`).
fn draw_preset(root: u64, vessel: u64, class: &VesselClass) -> usize {
    if class.presets.len() < 2 {
        return 0;
    }
    let total: i64 = class.presets.iter().map(|p| p.share).sum();
    let total = u64::try_from(total).unwrap_or(1).max(1);
    let mut r = draw(root, "vessel_preset", vessel, 0) % total;
    for (at, preset) in class.presets.iter().enumerate() {
        let share = u64::try_from(preset.share).unwrap_or(0);
        if r < share {
            return at;
        }
        r -= share;
    }
    class.presets.len() - 1
}

/// Draws the class of a vessel among `candidates` (indices in `classes`, by maximum crew).
fn draw_class(
    root: u64,
    vessel: u64,
    attempt: u64,
    candidates: &[usize],
    params: &ClassDraw,
    members: i64,
) -> usize {
    let c = centre(params, candidates.len(), members);
    let width = i128::from(params.width_in_ranks.max(1)) * SCALE;
    let weights: Vec<i128> = (0..candidates.len())
        .map(|rank| {
            let d = i128::try_from(rank).unwrap_or(0) * SCALE - c;
            exp_neg(d * d / (2 * width * width / SCALE))
        })
        .collect();
    let total: i128 = weights.iter().sum();
    let mut r = i128::from(draw(root, "vessel_class", vessel, attempt)) % total.max(1);
    for (rank, w) in weights.iter().enumerate() {
        if r < *w {
            return candidates[rank];
        }
        r -= w;
    }
    candidates[candidates.len() - 1]
}

/// The classes of every vessel, in the order of the fleets.
fn classes_of(
    root: u64,
    fleets: &[Fleet],
    classes: &[VesselClass],
    params: &ClassDraw,
    cap: &Cap,
) -> Result<Vec<(usize, usize)>, LoadError> {
    let mut by_size: Vec<usize> = (0..classes.len()).collect();
    by_size.sort_by(|a, b| {
        (classes[*a].crew_max, &classes[*a].id).cmp(&(classes[*b].crew_max, &classes[*b].id))
    });
    let mut capped: BTreeMap<&str, i64> = BTreeMap::new();
    let mut vessels = Vec::new();
    for (f, fleet) in fleets.iter().enumerate() {
        for id in &fleet.classes {
            match classes.iter().find(|c| &c.id == id) {
                None => return refuse("genesis.unknown_class", id.clone()),
                Some(c) if c.presets.is_empty() => {
                    return refuse("genesis.preset_missing", id.clone());
                }
                Some(_) => {}
            }
        }
        let crewable = |c: &VesselClass| match fleet.fixed_crew {
            Some(crew) => c.crew_min <= crew && crew <= c.crew_max,
            None => c.crew_min <= fleet.members,
        };
        let allowed: Vec<usize> = by_size
            .iter()
            .copied()
            .filter(|i| fleet.classes.contains(&classes[*i].id))
            .filter(|i| fleet.state.is_some() || !cap.reserved.contains(&classes[*i].id))
            .filter(|i| crewable(&classes[*i]))
            .collect();
        if fleet.vessels > 0 && allowed.is_empty() {
            return refuse("genesis.crew_insufficient", fleet.prefix.clone());
        }
        let mut minimum = 0;
        for _ in 0..fleet.vessels {
            let index = u64::try_from(vessels.len()).unwrap_or(0);
            let mut candidates = allowed.clone();
            let mut attempt = 0;
            let class = loop {
                let class = draw_class(root, index, attempt, &candidates, params, fleet.members);
                let full = match &fleet.state {
                    Some(state) if cap.classes.contains(&classes[class].id) => {
                        capped.get(state.as_str()).copied().unwrap_or(0) >= cap.vessels
                    }
                    _ => false,
                };
                if !full {
                    break class;
                }
                candidates.retain(|i| !cap.classes.contains(&classes[*i].id));
                if candidates.is_empty() {
                    return refuse("genesis.cap_exceeded", fleet.prefix.clone());
                }
                attempt += 1;
            };
            if let Some(state) = &fleet.state
                && cap.classes.contains(&classes[class].id)
            {
                *capped.entry(state.as_str()).or_insert(0) += 1;
            }
            minimum += fleet.fixed_crew.unwrap_or(classes[class].crew_min);
            vessels.push((f, class));
        }
        if minimum > fleet.members {
            return refuse("genesis.crew_insufficient", fleet.prefix.clone());
        }
    }
    Ok(vessels)
}

/// The crew of every vessel: between the minimum and the maximum of its class, `total` in all.
fn crews(
    root: u64,
    vessels: &[(usize, usize)],
    fleets: &[Fleet],
    classes: &[VesselClass],
    total: i64,
) -> Result<Vec<i64>, LoadError> {
    let floor = |(f, c): &(usize, usize)| fleets[*f].fixed_crew.unwrap_or(classes[*c].crew_min);
    let room = |(f, c): &(usize, usize)| match fleets[*f].fixed_crew {
        Some(_) => 0,
        None => classes[*c].crew_max - classes[*c].crew_min,
    };
    let mut crew: Vec<i64> = vessels.iter().map(floor).collect();
    let rest = total - crew.iter().sum::<i64>();
    let rooms: Vec<i64> = vessels.iter().map(room).collect();
    if rest < 0 || rest > rooms.iter().sum::<i64>() {
        return refuse(
            "genesis.crew_total_mismatch",
            format!(
                "{} à {} au lieu de {total}",
                total - rest,
                total - rest + rooms.iter().sum::<i64>()
            ),
        );
    }
    let weights: Vec<i128> = rooms
        .iter()
        .enumerate()
        .map(|(v, r)| {
            let pick = 1 + draw(root, "crew", u64::try_from(v).unwrap_or(0), 0) % 1000;
            i128::from(*r) * i128::from(pick)
        })
        .collect();
    let sum: i128 = weights.iter().sum::<i128>().max(1);
    let mut remainders = Vec::new();
    let mut given = 0;
    for (v, w) in weights.iter().enumerate() {
        let exact = i128::from(rest) * w;
        let share = i64::try_from(exact / sum).unwrap_or(0).min(rooms[v]);
        crew[v] += share;
        given += share;
        remainders.push((exact % sum, v));
    }
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut left = rest - given;
    while left > 0 {
        for (_, v) in &remainders {
            if left > 0 && crew[*v] - floor(&vessels[*v]) < rooms[*v] {
                crew[*v] += 1;
                left -= 1;
            }
        }
    }
    let mut aboard: BTreeMap<usize, i64> = BTreeMap::new();
    for ((f, _), n) in vessels.iter().zip(&crew) {
        *aboard.entry(*f).or_insert(0) += n;
    }
    for (f, n) in aboard {
        if n > fleets[f].members {
            return refuse("genesis.crew_insufficient", fleets[f].prefix.clone());
        }
    }
    Ok(crew)
}

/// Places `occupied` vessels at docks: each establishment takes its share of the docks (largest
/// remainders), filled by dockable vessels of its port drawn in turn; what an establishment
/// cannot fill goes to the others, in the same draw.
fn docks(
    root: u64,
    vessels: &mut [Vessel],
    classes: &[VesselClass],
    ports: &[Port],
    occupied: i64,
) -> Result<(), LoadError> {
    let total: i64 = ports.iter().filter_map(|p| p.docks).sum();
    let mut quotas: Vec<i64> = vec![0; ports.len()];
    let mut remainders = Vec::new();
    for (e, port) in ports.iter().enumerate() {
        let Some(docks) = port.docks else { continue };
        let exact = i128::from(occupied) * i128::from(docks);
        quotas[e] = i64::try_from(exact / i128::from(total.max(1))).unwrap_or(0);
        remainders.push((exact % i128::from(total.max(1)), e));
    }
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut left = occupied - quotas.iter().sum::<i64>();
    for (_, e) in &remainders {
        if left > 0 {
            quotas[*e] += 1;
            left -= 1;
        }
    }
    for (e, port) in ports.iter().enumerate() {
        if quotas[e] > port.docks.unwrap_or(0) {
            return refuse(
                "genesis.dock_capacity_exceeded",
                format!("{e}: {}", quotas[e]),
            );
        }
    }
    let mut waiting: Vec<Vec<usize>> = vec![Vec::new(); ports.len()];
    for (v, vessel) in vessels.iter().enumerate() {
        if classes[vessel.class].dockable {
            waiting[vessel.place].push(v);
        }
    }
    for list in &mut waiting {
        list.sort_by_key(|v| (draw(root, "dock", u64::try_from(*v).unwrap_or(0), 0), *v));
        list.reverse();
    }
    let mut taken: Vec<i64> = vec![0; ports.len()];
    let mut moor = |e: usize, waiting: &mut Vec<Vec<usize>>, vessels: &mut [Vessel]| {
        let v = waiting[e].pop()?;
        taken[e] += 1;
        vessels[v].dock = Some(taken[e]);
        Some(())
    };
    let mut placed = 0;
    for (e, quota) in quotas.iter().enumerate() {
        for _ in 0..*quota {
            if moor(e, &mut waiting, vessels).is_some() {
                placed += 1;
            }
        }
    }
    let mut progress = true;
    while placed < occupied && progress {
        progress = false;
        for (_, e) in &remainders {
            let free = ports[*e].docks.unwrap_or(0)
                > vessels
                    .iter()
                    .filter(|v| v.place == *e && v.dock.is_some())
                    .count() as i64;
            if placed < occupied && free && moor(*e, &mut waiting, vessels).is_some() {
                placed += 1;
                progress = true;
            }
        }
    }
    if placed < occupied {
        return refuse(
            "genesis.docked_count_mismatch",
            format!("{placed} au lieu de {occupied}"),
        );
    }
    Ok(())
}

/// Gives the moored vessels of each port their numbers: the small hulls from the first dock up, by
/// growing length, the hulls of `large_from` metres and more from the last dock down. The free
/// docks stay between them, so that the docks of the large carriers follow each other.
pub(crate) fn number_docks(
    vessels: &mut [Vessel],
    classes: &[VesselClass],
    ports: &[Port],
    large_from: i64,
) {
    let mut moored: Vec<Vec<usize>> = vec![Vec::new(); ports.len()];
    for (v, vessel) in vessels.iter().enumerate() {
        if vessel.dock.is_some() {
            moored[vessel.place].push(v);
        }
    }
    for (list, port) in moored.iter_mut().zip(ports) {
        let length = |v: usize, vessels: &[Vessel]| classes[vessels[v].class].length;
        list.sort_by_key(|v| (length(*v, vessels), vessels[*v].dock, *v));
        let large = list.partition_point(|v| length(*v, vessels) < large_from);
        let free = port.docks.unwrap_or(0) - list.len() as i64;
        for (rank, v) in list.iter().enumerate() {
            let shift = if rank < large { 1 } else { 1 + free };
            vessels[*v].dock = Some(rank as i64 + shift);
        }
    }
}

/// The vessels of the fleets, with their class, crew and place.
pub(crate) fn vessels(
    root: u64,
    fleets: &[Fleet],
    classes: &[VesselClass],
    rules: &Rules,
    ports: &[Port],
) -> Result<Vec<Vessel>, LoadError> {
    let drawn = classes_of(root, fleets, classes, rules.draw, rules.cap)?;
    let crew = crews(root, &drawn, fleets, classes, rules.crew_total)?;
    let mut counts: BTreeMap<usize, i64> = BTreeMap::new();
    let mut vessels: Vec<Vessel> = Vec::new();
    for (index, ((f, class), crew)) in drawn.into_iter().zip(crew).enumerate() {
        let k = counts.entry(f).or_insert(0);
        *k += 1;
        let port = fleets[f].port;
        vessels.push(Vessel {
            fleet: f,
            class,
            preset: draw_preset(root, u64::try_from(index).unwrap_or(0), &classes[class]),
            registration: format!("{}-{:02}", fleets[f].prefix, k),
            crew,
            place: ports[port].neighbour.unwrap_or(port),
            dock: None,
        });
    }
    let mut seen = std::collections::BTreeSet::new();
    for v in &vessels {
        if !seen.insert(v.registration.as_str()) {
            return refuse("genesis.duplicate_registration", v.registration.clone());
        }
    }
    docks(root, &mut vessels, classes, ports, rules.occupied)?;
    Ok(vessels)
}

/// The members of every crew: a profession drawn from the profile of the organization, without
/// putting back, and a first name and a name drawn from the lists.
pub(crate) fn members(
    root: u64,
    vessels: &[Vessel],
    fleets: &[Fleet],
    first_names: &[String],
    names: &[String],
) -> Result<Vec<Member>, LoadError> {
    let mut pools: Vec<Vec<(String, i64)>> = fleets.iter().map(|f| f.professions.clone()).collect();
    let mut members = Vec::new();
    for (v, vessel) in vessels.iter().enumerate() {
        for _ in 0..vessel.crew {
            let n = u64::try_from(members.len()).unwrap_or(0);
            let pool = &mut pools[vessel.fleet];
            let left: i64 = pool.iter().map(|(_, k)| k).sum();
            if left <= 0 {
                return refuse(
                    "genesis.crew_insufficient",
                    fleets[vessel.fleet].prefix.clone(),
                );
            }
            let mut r =
                i64::try_from(draw(root, "profession", n, 0) % u64::try_from(left).unwrap_or(1))
                    .unwrap_or(0);
            let mut profession = String::new();
            for (p, k) in pool.iter_mut() {
                if r < *k {
                    *k -= 1;
                    profession = p.clone();
                    break;
                }
                r -= *k;
            }
            let pick = |kind: &str, list: &[String]| {
                let len = u64::try_from(list.len()).unwrap_or(1);
                list[usize::try_from(draw(root, kind, n, 0) % len).unwrap_or(0)].clone()
            };
            members.push(Member {
                vessel: v,
                name: format!(
                    "{} {}",
                    pick("first_name", first_names),
                    pick("name", names)
                ),
                profession,
            });
        }
    }
    Ok(members)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixed_point_logarithm_and_exponential_are_close_to_the_real_ones() {
        for x in [1_u64, 6, 40, 400, 1500] {
            let value = log2_q32(x) as f64 / 4_294_967_296.0;
            assert!((value - (x as f64).log2()).abs() < 1e-6, "{x}");
        }
        for x in [0.0_f64, 0.5, 2.0, 8.0] {
            let value = exp_neg((x * 1e9) as i128) as f64 / 1e9;
            assert!((value - (-x).exp()).abs() < 1e-6, "{x}");
        }
    }

    #[test]
    fn the_centre_goes_from_the_lightest_to_the_heaviest_class() {
        let params = ClassDraw {
            lightest_members: 6,
            heaviest_members: 1500,
            width_in_ranks: 1,
        };
        assert_eq!(centre(&params, 4, 6), 0);
        assert_eq!(centre(&params, 4, 1500), 3 * SCALE);
        assert_eq!(centre(&params, 4, 3), 0);
        assert!(centre(&params, 5, 400) > 2 * SCALE);
    }

    #[test]
    fn small_hulls_take_the_first_docks_and_large_ones_the_last() {
        let class = |length: i64| VesselClass {
            id: length.to_string(),
            crew_min: 0,
            crew_max: 0,
            dockable: true,
            length,
            container_slots: 0,
            presets: Vec::new(),
        };
        let classes = [class(120), class(18), class(60), class(360)];
        let vessel = |class, dock| Vessel {
            fleet: 0,
            class,
            preset: 0,
            registration: String::new(),
            crew: 0,
            place: 0,
            dock,
        };
        let mut vessels = [
            vessel(3, Some(1)),
            vessel(2, Some(2)),
            vessel(1, None),
            vessel(0, Some(5)),
            vessel(1, Some(6)),
        ];
        let port = Port {
            docks: Some(7),
            neighbour: None,
        };
        number_docks(&mut vessels, &classes, &[port], 120);
        let docks: Vec<_> = vessels.iter().map(|vessel| vessel.dock).collect();
        assert_eq!(docks, [Some(7), Some(2), None, Some(6), Some(1)]);
    }
}
