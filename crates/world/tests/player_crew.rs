//! A player in the crew of another one (`docs/decisions/2026-12-24-equipage-de-joueurs.md`):
//! invitation in the port, answer, what stays with the captain, departure of the guest.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{
    EntityId, Intent, IntentBody, IntentRejection, IntentStatus, Kernel, KernelSnapshot,
    LinkStatus, PilotVessel, PilotView, RadarImage, RefuelView, VesselLink, VesselState,
};
use starting_world::Sources;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The game file with a second account, and enough money to buy any vessel.
fn sources() -> Sources {
    let mut files = Sources::read(
        &root().join("data/monde-depart"),
        &root().join("data/catalogue"),
    )
    .expect("the starting files");
    files.settlement = files
        .settlement
        .lines()
        .map(|line| match line.starts_with("solde_du_joueur = ") {
            true => "solde_du_joueur = 1000000000\n".to_owned(),
            false => format!("{line}\n"),
        })
        .collect();
    if files.game.matches("[[compte]]").count() < 2 {
        let account = files.game.split_once("[[compte]]").expect("an account").1;
        let second = account
            .lines()
            .filter(|line| !line.starts_with("vaisseau = "))
            .map(|line| format!("{}\n", line.replace("compte-test", "compte-b")))
            .collect::<String>();
        files.game.push_str(&format!("\n[[compte]]{second}"));
    }
    files
}

struct Crew {
    kernel: Kernel,
    /// The world before the players move.
    start: KernelSnapshot,
    captain: EntityId,
    guest: EntityId,
    station: EntityId,
    tick_ms: u64,
}

impl Crew {
    fn submit(&mut self, who: EntityId, id: &str, body: IntentBody) -> Result<(), &'static str> {
        self.submit_at(2, who, id, body)
    }

    fn submit_at(
        &mut self,
        tick: u64,
        who: EntityId,
        id: &str,
        body: IntentBody,
    ) -> Result<(), &'static str> {
        self.kernel
            .submit_intent(
                tick,
                &Intent {
                    intent_id: id.into(),
                    character: who,
                    session_character: who,
                    body,
                },
            )
            .map(|_| ())
            .map_err(|refusal| match refusal {
                IntentRejection::Crew(refusal) => refusal.reason(),
                IntentRejection::Shipyard(reason) => reason,
                IntentRejection::Departure(refusal) => refusal.reason(),
                other => panic!("{other:?}"),
            })
    }

    fn vessel_of(&self, who: EntityId) -> EntityId {
        self.kernel.vessel_view(who).expect("aboard").vessel
    }

    fn walk(&mut self, who: EntityId, module: u32, present: bool) {
        let body = IntentBody::StationPresence {
            module,
            x_mm: 1000,
            y_mm: 1000,
            armed: false,
            present,
        };
        let id = format!("walk-{}-{module}-{present}", who.0);
        self.submit(who, &id, body).expect("the port is open");
    }

    fn invite(&mut self) -> Result<(), &'static str> {
        let body = IntentBody::CrewInvite {
            character: self.guest,
        };
        self.submit(self.captain, "invite", body)
    }

    fn join(&mut self) {
        self.invite().expect("invited");
        let body = IntentBody::CrewInviteAnswer { accepted: true };
        self.submit(self.guest, "accept", body).expect("aboard");
    }
}

/// The module of the port where the shipyard stands.
fn shipyard(kernel: &Kernel, station: EntityId) -> u32 {
    let shop = kernel.vessel_offers().next().unwrap().1.shop.clone();
    let layout: serde_json::Value =
        serde_json::from_str(kernel.place_layout(station).expect("a port").1).unwrap();
    let modules = layout["modules"].as_array().unwrap();
    let stands = |module: &&serde_json::Value| {
        module["function"] == *shop
            || module["places"]
                .as_array()
                .is_some_and(|places| places.iter().any(|place| *place == *shop))
    };
    modules.iter().find(stands).expect("a shipyard")["id"]
        .as_u64()
        .unwrap() as u32
}

/// Two players in the same port, each with the vessel it starts with.
fn met() -> Crew {
    static WORLD: OnceLock<(Kernel, KernelSnapshot, EntityId, EntityId, u64)> = OnceLock::new();
    let (kernel, start, captain, guest, tick_ms) = WORLD
        .get_or_init(|| {
            let loaded = world::starting::load_files(&root(), &sources()).expect("the world loads");
            let of = |rank: usize| {
                loaded
                    .kernel
                    .controlled_character(&loaded.accounts[rank])
                    .expect("a played character")
            };
            let (captain, guest) = (of(0), of(1));
            let mut kernel = loaded.kernel;
            kernel.advance_to(1).unwrap();
            let start = kernel.snapshot(1).unwrap();
            let time = world::read_time(&world::Layout::under(&root())).expect("the time");
            (kernel, start, captain, guest, time.region_tick_ms)
        })
        .clone();
    let vessel = kernel.vessel_view(captain).expect("aboard").vessel;
    let station = kernel.moored_at(vessel).expect("moored");
    let mut crew = Crew {
        kernel,
        start,
        captain,
        guest,
        station,
        tick_ms,
    };
    let module = shipyard(&crew.kernel, station);
    crew.walk(captain, module, true);
    crew.walk(guest, module, true);
    crew
}

/// The captain commands a vessel with room for a guest: the dearest one on sale.
fn equipped() -> Crew {
    let mut crew = met();
    let module = shipyard(&crew.kernel, crew.station);
    let offer = crew
        .kernel
        .vessel_offers()
        .max_by_key(|(_, offer)| offer.price_credits)
        .unwrap()
        .0;
    let body = IntentBody::VesselOrder {
        module,
        offer,
        trade_in: false,
    };
    crew.submit(crew.captain, "vessel", body).unwrap();
    crew.walk(crew.captain, module, true);
    crew
}

#[test]
fn a_guest_joins_the_captain_and_finds_its_vessel_again() {
    let mut crew = equipped();
    let snapshot = crew.start.clone();
    let former = crew.vessel_of(crew.guest);
    let seen = crew.kernel.players_in_port(crew.captain);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].character, crew.guest);
    assert!(crew.kernel.crew_invitation(crew.guest).is_none());
    crew.invite().unwrap();
    assert!(crew.kernel.crew_invitation(crew.guest).is_some());
    let accept = IntentBody::CrewInviteAnswer { accepted: true };
    crew.submit(crew.guest, "accept", accept.clone()).unwrap();
    // The same intent sent again is recognised, so nobody boards twice.
    let resent = Intent {
        intent_id: "accept".into(),
        character: crew.guest,
        session_character: crew.guest,
        body: accept,
    };
    assert!(matches!(
        crew.kernel.intent_status(&resent),
        kernel::IntentStatus::Same(_)
    ));
    assert_eq!(crew.vessel_of(crew.guest), crew.vessel_of(crew.captain));
    assert!(crew.kernel.is_crew_guest(crew.guest));
    assert!(!crew.kernel.is_crew_guest(crew.captain));
    assert!(crew.kernel.crew_invitation(crew.guest).is_none());
    assert_eq!(crew.kernel.moored_at(former), Some(crew.station));

    crew.submit(crew.guest, "leave", IntentBody::CrewLeave)
        .unwrap();
    assert_eq!(crew.vessel_of(crew.guest), former);
    assert!(!crew.kernel.is_crew_guest(crew.guest));

    // The world goes on, and its facts rebuild the same one.
    crew.kernel.advance_to(10).unwrap();
    let log = crew.kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("replayed");
    assert_eq!(restored.vessel_view(crew.guest).unwrap().vessel, former);
    assert!(!restored.is_crew_guest(crew.guest));
}

#[test]
fn only_the_captain_decides_for_the_vessel() {
    let mut crew = equipped();
    crew.join();
    let destination = "1".to_owned();
    for (id, body) in [
        ("nav", IntentBody::NavReset),
        ("transponder", IntentBody::TransponderSet { on: false }),
        ("radar", IntentBody::RadarSet { on: false }),
        (
            "join",
            IntentBody::VesselJoin {
                registration: "any".into(),
                acceleration_mm_s2: 1000,
            },
        ),
        (
            "give",
            IntentBody::FuelGive {
                registration: "any".into(),
                quantity: 1,
            },
        ),
        (
            "go",
            IntentBody::DepartureOrder {
                destination,
                acceleration_mm_s2: 1000,
            },
        ),
    ] {
        assert_eq!(
            crew.submit(crew.guest, id, body),
            Err("crew.captain_only"),
            "{id}"
        );
    }
    // The work of the crew stays open to it: here, the ramp of the hold.
    let body = IntentBody::RampCommand { open: true };
    assert_eq!(crew.submit(crew.guest, "ramp", body), Ok(()));
    let body = IntentBody::CrewInvite {
        character: crew.captain,
    };
    assert_eq!(
        crew.submit(crew.guest, "other", body),
        Err("crew.not_in_command")
    );
    // The captain takes no other vessel with a guest aboard the one it commands.
    let module = shipyard(&crew.kernel, crew.station);
    let offer = crew.kernel.vessel_offers().next().unwrap().0;
    let body = IntentBody::VesselOrder {
        module,
        offer,
        trade_in: false,
    };
    assert_eq!(
        crew.submit(crew.captain, "again", body),
        Err("shipyard.crew_aboard")
    );
}

#[test]
fn an_invitation_needs_the_port_a_place_and_an_answer() {
    let mut crew = met();
    assert_eq!(crew.invite(), Err("crew.no_place"));
    let mut crew = equipped();
    let answer = |accepted| IntentBody::CrewInviteAnswer { accepted };
    assert_eq!(
        crew.submit(crew.guest, "early", answer(true)),
        Err("crew.not_invited")
    );
    let module = shipyard(&crew.kernel, crew.station);
    crew.walk(crew.guest, module, false);
    assert_eq!(crew.invite(), Err("crew.not_in_port"));
    let mut crew = equipped();
    crew.invite().unwrap();
    crew.submit(crew.guest, "no", answer(false)).unwrap();
    assert!(crew.kernel.crew_invitation(crew.guest).is_none());
    assert_eq!(
        crew.submit(crew.guest, "late", answer(true)),
        Err("crew.not_invited")
    );
}

#[test]
fn the_captain_sends_a_guest_back() {
    let mut crew = equipped();
    let former = crew.vessel_of(crew.guest);
    crew.join();
    let vessel = crew.vessel_of(crew.captain);
    assert!(matches!(
        crew.kernel.vessel_state(vessel),
        Ok(VesselState::Moored { .. })
    ));
    // The captain is one of the two members and is no guest.
    let dismissed: Vec<_> = [1, 2]
        .into_iter()
        .map(|member| {
            let id = format!("dismiss-{member}");
            crew.submit(crew.captain, &id, IntentBody::CrewDismiss { member })
        })
        .collect();
    assert!(dismissed.contains(&Ok(())));
    assert!(dismissed.contains(&Err("crew.unknown_member")));
    assert_eq!(crew.vessel_of(crew.guest), former);
    assert!(!crew.kernel.is_crew_guest(crew.guest));
}

/// Two players, each at the console of its own vessel, moored in the same port.
fn at_the_consoles() -> Crew {
    let mut crew = met();
    let module = shipyard(&crew.kernel, crew.station);
    for who in [crew.captain, crew.guest] {
        crew.walk(who, module, false);
        for piece in crew.kernel.vessel_view(who).unwrap().plan.pieces {
            let id = format!("to-{}-{}", who.0, piece.piece);
            let room = piece.piece.clone();
            let _ = crew.kernel.submit_intent(
                2,
                &Intent {
                    intent_id: id,
                    character: who,
                    session_character: who,
                    body: IntentBody::RoomMove { room },
                },
            );
            if crew.kernel.pilot_view(who, 0) != PilotView::Unavailable {
                break;
            }
        }
    }
    crew
}

impl Crew {
    /// Time of a tick, in world milliseconds.
    fn time_ms(&self, tick: u64) -> i64 {
        i64::try_from(tick * self.tick_ms).unwrap()
    }

    fn console(&self, who: EntityId, tick: u64) -> PilotVessel {
        match self.kernel.pilot_view(who, self.time_ms(tick)) {
            PilotView::On(image) => image.vessel.expect("a vessel"),
            PilotView::Unavailable => panic!("at the console"),
        }
    }

    /// What the vessel of `who` knows of the other one.
    fn link(&self, who: EntityId, tick: u64) -> VesselLink {
        let [link] = &self.console(who, tick).links[..] else {
            panic!("one other player")
        };
        link.clone()
    }

    fn join_order(&self, who: EntityId, tick: u64) -> IntentBody {
        IntentBody::VesselJoin {
            registration: self.link(who, tick).registration,
            acceleration_mm_s2: self.console(who, tick).max_acceleration.unwrap(),
        }
    }

    fn gift(&self, who: EntityId, tick: u64, quantity: i64) -> IntentBody {
        IntentBody::FuelGive {
            registration: self.link(who, tick).registration,
            quantity,
        }
    }

    /// `who` leaves for another port of the same central body, then cuts its thrust.
    fn drifts(&mut self, who: EntityId, tick: u64, until: u64) {
        self.departs(who, tick).expect("a port within reach");
        self.kernel.advance_to(until).unwrap();
        self.submit_at(
            until,
            who,
            &format!("cut-{}-{until}", who.0),
            IntentBody::NavReset,
        )
        .expect("under way");
    }

    /// The tick at which the vessel of `who` stands alongside the other one.
    fn alongside(&mut self, who: EntityId, from: u64) -> u64 {
        (from..from + 200_000)
            .step_by(50)
            .find(|&tick| {
                self.kernel.advance_to(tick).unwrap();
                self.link(who, tick).status == LinkStatus::Alongside
            })
            .expect("the vessels meet")
    }
}

/// A vessel without a transponder is a bare echo on the radar of the others (RD, PR3).
#[test]
fn a_mute_vessel_is_a_bare_echo() {
    let mut crew = at_the_consoles();
    let (captain, guest) = (crew.captain, crew.guest);
    crew.drifts(guest, 3, 60);
    let registration = crew.link(captain, 60).registration;
    let join = crew.join_order(captain, 60);
    crew.submit_at(60, captain, "join", join).unwrap();
    let blips = |crew: &Crew, tick| match crew.kernel.radar(captain, crew.time_ms(tick)) {
        RadarImage::On { blips } => blips,
        other => panic!("the radar is on: {other:?}"),
    };
    // On its way to the other one, the captain ends up having it within the range of the radar.
    let (near, named, own) = (61..200_061)
        .step_by(10)
        .find_map(|tick| {
            crew.kernel.advance_to(tick).unwrap();
            let named = blips(&crew, tick);
            let own = named.iter().find(|b| b.registration == registration);
            own.cloned().map(|own| (tick, named, own))
        })
        .expect("in range");
    let mute = IntentBody::TransponderSet { on: false };
    crew.submit_at(near, guest, "mute", mute).unwrap();
    let seen = blips(&crew, near);
    assert_eq!(seen.len(), named.len());
    let echo = seen
        .iter()
        .find(|b| (b.dx_m, b.dy_m) == (own.dx_m, own.dy_m));
    let echo = echo.expect("still an echo");
    assert!(echo.registration.is_empty() && echo.vessel_class.is_empty());
}

#[test]
fn a_player_joins_another_adrift_and_gives_it_fuel() {
    let mut crew = at_the_consoles();
    let (captain, guest) = (crew.captain, crew.guest);
    assert_eq!(crew.link(captain, 2).status, LinkStatus::InPort);
    let join = crew.join_order(captain, 2);
    assert_eq!(
        crew.submit(captain, "early", join.clone()),
        Err("departure.target_not_adrift")
    );
    crew.drifts(guest, 3, 60);
    assert_eq!(crew.link(captain, 60).status, LinkStatus::Adrift);
    assert!(crew.link(captain, 60).distance_m > 0);
    let gift = crew.gift(captain, 60, 1);
    assert_eq!(
        crew.submit_at(60, captain, "far", gift),
        Err("departure.not_alongside")
    );
    crew.submit_at(60, captain, "join", join.clone()).unwrap();
    let resent = Intent {
        intent_id: "join".into(),
        character: captain,
        session_character: captain,
        body: join,
    };
    assert!(matches!(
        crew.kernel.intent_status(&resent),
        IntentStatus::Same(_)
    ));
    assert_eq!(crew.link(guest, 61).status, LinkStatus::Joining);
    let met = crew.alongside(captain, 61);
    assert_eq!(crew.link(captain, met).status, LinkStatus::Alongside);
    assert_eq!(crew.link(guest, met).status, LinkStatus::Joined);

    // Fuel goes from the one that joined to the other, and nothing is lost.
    let tanks = |crew: &Crew| {
        (
            crew.console(captain, met).fuel,
            crew.console(guest, met).fuel,
        )
    };
    let before = tanks(&crew);
    let account = crew.kernel.credit_balance(guest);
    let given = 10.min(crew.link(captain, met).room);
    assert!(given > 0, "the vessel burnt something: {before:?}");
    let gift = crew.gift(captain, met, given);
    crew.submit_at(met, captain, "give", gift).unwrap();
    assert_eq!(tanks(&crew), (before.0 - given, before.1 + given));
    let back = crew.gift(guest, met, given);
    assert_eq!(
        crew.submit_at(met, guest, "back", back),
        Err("departure.not_alongside")
    );
    assert_eq!(crew.kernel.credit_balance(guest), account, "it is a gift");
    let too_much = crew.gift(captain, met, before.0 + 1);
    assert_eq!(
        crew.submit_at(met, captain, "all", too_much),
        Err("departure.bad_quantity")
    );

    // The world replays the same.
    let log = crew.kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&crew.start, log, head).expect("replayed");
    let now = crew.time_ms(met);
    for who in [captain, guest] {
        assert_eq!(
            restored.pilot_view(who, now),
            crew.kernel.pilot_view(who, now)
        );
    }
}

#[test]
fn a_vessel_adrift_joins_another_and_each_goes_its_way() {
    let mut crew = at_the_consoles();
    let (captain, guest) = (crew.captain, crew.guest);
    crew.drifts(guest, 3, 60);
    crew.drifts(captain, 61, 90);
    let join = crew.join_order(captain, 90);
    crew.submit_at(90, captain, "join", join).unwrap();
    // The one that is joined waits.
    let away = crew.join_order(guest, 91);
    assert!(crew.submit_at(91, guest, "away", away).is_err());
    let met = crew.alongside(captain, 91);
    crew.drifts(captain, met, met + 25);
    assert_eq!(crew.link(guest, met + 25).status, LinkStatus::Adrift);
    assert!(crew.link(guest, met + 25).distance_m > 0);
    crew.kernel.check_live_state().unwrap();
}

/// Specs/noyau/rendez-vous.md, section 3.4 ter: the one that joined goes around the other under
/// thrust; RESET NAV ends it, and JOINDRE brings it back.
#[test]
fn a_vessel_goes_around_the_one_it_joined() {
    let mut crew = at_the_consoles();
    let (captain, guest) = (crew.captain, crew.guest);
    let around = |retrograde| IntentBody::VesselCircle {
        radius_m: 1_000,
        lap_s: 600,
        retrograde,
    };
    crew.drifts(guest, 3, 60);
    assert_eq!(
        crew.submit_at(60, captain, "early", around(false)),
        Err("departure.not_alongside")
    );
    let join = crew.join_order(captain, 60);
    crew.submit_at(60, captain, "join", join).unwrap();
    let met = crew.alongside(captain, 61);
    let wide = IntentBody::VesselCircle {
        radius_m: 50_000,
        lap_s: 600,
        retrograde: false,
    };
    assert_eq!(
        crew.submit_at(met, captain, "wide", wide),
        Err("departure.bad_orbit")
    );
    crew.submit_at(met, captain, "around", around(true))
        .unwrap();
    let resent = |retrograde| Intent {
        intent_id: "around".into(),
        character: captain,
        session_character: captain,
        body: around(retrograde),
    };
    let recorded = |retrograde| {
        matches!(
            crew.kernel.intent_status(&resent(retrograde)),
            IntentStatus::Same(_)
        )
    };
    assert!(recorded(true));
    assert!(!recorded(false));

    let later = met + 30;
    crew.kernel.advance_to(later).unwrap();
    for who in [captain, guest] {
        assert_eq!(crew.link(who, later).status, LinkStatus::Circling);
        assert!((900..=1_100).contains(&crew.link(who, later).distance_m));
    }
    let other = crew.link(captain, later);
    let console = crew.console(captain, later);
    let circle = console.circle.expect("on its circle");
    assert_eq!(circle.registration, other.registration);
    assert_eq!((circle.radius_m, circle.lap_ms), (1_000, 600_000));
    assert!(circle.mean_motion_ndeg_per_day < 0);
    assert!(circle.dry_ms > crew.time_ms(later));
    assert_eq!(crew.console(guest, later).circle, None);
    assert!(console.fuel < crew.console(captain, met).fuel);
    assert!(refuel(&crew, captain, later).is_none(), "under thrust");
    let gift = crew.gift(captain, later, 1);
    assert_eq!(
        crew.submit_at(later, captain, "give", gift),
        Err("departure.not_alongside")
    );
    crew.kernel.check_live_state().unwrap();
    let log = crew.kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&crew.start, log, head).expect("replayed");
    let now = crew.time_ms(later);
    assert_eq!(
        restored.pilot_view(captain, now),
        crew.kernel.pilot_view(captain, now)
    );

    let join = crew.join_order(captain, later);
    crew.submit_at(later, captain, "back", join).unwrap();
    let met = crew.alongside(captain, later + 1);
    crew.submit_at(met, captain, "again", around(false))
        .unwrap();
    crew.kernel.advance_to(met + 5).unwrap();
    crew.submit_at(met + 5, captain, "stop", IntentBody::NavReset)
        .unwrap();
    assert_eq!(crew.console(captain, met + 5).circle, None);
    assert_eq!(crew.link(guest, met + 5).status, LinkStatus::Adrift);
}

impl Crew {
    /// `who` leaves for another port of the same central body; the first the vessel can reach.
    fn departs(&mut self, who: EntityId, tick: u64) -> Result<(), &'static str> {
        let acceleration = self.console(who, tick).max_acceleration.unwrap();
        let docks: Vec<String> = self.kernel.docks().iter().map(|d| d.1.clone()).collect();
        let mut answer = Err("no port");
        for (rank, destination) in docks.into_iter().enumerate() {
            let body = IntentBody::DepartureOrder {
                destination,
                acceleration_mm_s2: acceleration,
            };
            answer = self.submit_at(tick, who, &format!("leave-{}-{tick}-{rank}", who.0), body);
            if answer.is_ok() {
                break;
            }
        }
        answer
    }
}

/// The tanker the world sends to `who`, and what is on offer or under way.
fn refuel(crew: &Crew, who: EntityId, tick: u64) -> Option<RefuelView> {
    crew.console(who, tick).refuel
}

#[test]
fn a_tanker_comes_fills_the_tank_and_is_paid() {
    let mut crew = at_the_consoles();
    let captain = crew.captain;
    assert!(refuel(&crew, captain, 2).is_none(), "moored");
    assert_eq!(
        crew.submit(captain, "moored", IntentBody::RefuelRequest),
        Err("departure.not_in_flight")
    );
    crew.drifts(captain, 3, 60);
    let Some(RefuelView::Offered {
        arrives_ms,
        fuel,
        price,
    }) = refuel(&crew, captain, 60)
    else {
        panic!("a tanker is free: {:?}", refuel(&crew, captain, 60));
    };
    assert!(fuel > 0 && price > 0 && arrives_ms > crew.time_ms(60));
    let account = crew.kernel.credit_balance(captain);
    let before = crew.console(captain, 60).fuel;
    crew.submit_at(60, captain, "refuel", IntentBody::RefuelRequest)
        .unwrap();
    assert_eq!(
        crew.submit_at(60, captain, "again", IntentBody::RefuelRequest),
        Err("departure.refuelling")
    );
    let step = |crew: &mut Crew, from: u64, done: &dyn Fn(&Option<RefuelView>) -> bool| {
        (from..from + 5_000)
            .find(|&tick| {
                crew.kernel.advance_to(tick).unwrap();
                done(&refuel(crew, captain, tick))
            })
            .expect("the tanker does its work")
    };
    let coming = step(&mut crew, 61, &|view| {
        matches!(
            view,
            Some(RefuelView::Coming {
                arrives_ms: Some(_),
                ..
            })
        )
    });
    let filling = step(&mut crew, coming, &|view| {
        matches!(view, Some(RefuelView::Filling { .. }))
    });
    let filled = step(&mut crew, filling, &|view| {
        !matches!(view, Some(RefuelView::Filling { .. }))
    });
    assert_eq!(crew.console(captain, filled).fuel, before + fuel);
    let paid = account.unwrap() - crew.kernel.credit_balance(captain).unwrap();
    assert_eq!(paid, price);
    crew.kernel.check_live_state().unwrap();
    // The vessel is free to go again.
    crew.drifts(captain, filled, filled + 25);

    let log = crew.kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&crew.start, log, head).expect("replayed");
    let now = crew.time_ms(filled + 25);
    assert_eq!(
        restored.pilot_view(captain, now),
        crew.kernel.pilot_view(captain, now)
    );
}

/// Both players ask while their engines push: each gets its own tanker, drifts until it is
/// served, and is refused a departure meanwhile.
#[test]
fn a_request_cuts_the_engines_and_holds_the_vessel() {
    let mut crew = at_the_consoles();
    let players = [crew.captain, crew.guest];
    for who in players {
        crew.departs(who, 3).unwrap();
    }
    crew.kernel.advance_to(60).unwrap();
    for who in players {
        assert!(matches!(
            refuel(&crew, who, 60),
            Some(RefuelView::Offered { .. })
        ));
        let id = format!("refuel-{}", who.0);
        crew.submit_at(60, who, &id, IntentBody::RefuelRequest)
            .unwrap();
        assert_eq!(crew.departs(who, 60), Err("departure.refuelling"));
    }
    crew.kernel.advance_to(62).unwrap();
    for who in players {
        assert_eq!(crew.link(who, 62).status, LinkStatus::Adrift);
    }
    let tankers = players.map(|who| match refuel(&crew, who, 62) {
        Some(RefuelView::Coming { name, .. }) => name,
        other => panic!("{other:?}"),
    });
    assert_ne!(tankers[0], tankers[1]);
    let before = players.map(|who| crew.console(who, 62).fuel);
    crew.kernel.advance_to(4_000).unwrap();
    for (who, before) in players.into_iter().zip(before) {
        assert!(crew.console(who, 4_000).fuel > before);
        crew.departs(who, 4_000).expect("free to go");
    }
    crew.kernel.check_live_state().unwrap();
}
