//! A player in the crew of another one (`docs/decisions/2026-12-24-equipage-de-joueurs.md`):
//! invitation in the port, answer, what stays with the captain, departure of the guest.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kernel::{EntityId, Intent, IntentBody, IntentRejection, Kernel, KernelSnapshot, VesselState};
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
}

impl Crew {
    fn submit(&mut self, who: EntityId, id: &str, body: IntentBody) -> Result<(), &'static str> {
        self.kernel
            .submit_intent(
                2,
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
    static WORLD: OnceLock<(Kernel, KernelSnapshot, EntityId, EntityId)> = OnceLock::new();
    let (kernel, start, captain, guest) = WORLD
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
            (kernel, start, captain, guest)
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
