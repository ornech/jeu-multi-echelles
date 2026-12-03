use cucumber::{given, then, when};
use kernel::{EntityId, FactPayload, FlightError, Owner, SubmitError};

use crate::{KernelWorld, common};

const OUTER: EntityId = EntityId(10);
const INNER: EntityId = EntityId(11);
const OWNER: EntityId = EntityId(12);
const MEMBER: EntityId = EntityId(13);
const VESSEL: EntityId = EntityId(14);
const CREW: EntityId = EntityId(15);
const OTHER_VESSEL: EntityId = EntityId(16);

#[derive(Debug, Default)]
pub struct Registration {
    members: Vec<EntityId>,
    outcome: Option<Result<(), SubmitError>>,
    before: usize,
    place_result: Option<Option<EntityId>>,
    position_result: Option<Result<kernel::OrbitalPoint, FlightError>>,
}

fn record(w: &mut KernelWorld, payload: FactPayload) {
    w.kernel.record_world_fact(100, payload).unwrap();
}

fn setup(w: &mut KernelWorld, outer_exists: bool, member: bool, assigned: bool) {
    w.kernel = common::kernel_with_catalog();
    for place in [INNER].into_iter().chain(outer_exists.then_some(OUTER)) {
        record(
            w,
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: None,
                reason: common::reason(),
            },
        );
    }
    for character in [OWNER].into_iter().chain(member.then_some(MEMBER)) {
        record(
            w,
            FactPayload::CharacterCreationCompleted {
                character,
                name: "Test".into(),
                place: INNER,
                reason: common::reason(),
            },
        );
    }
    w.registration.members = member.then_some(MEMBER).into_iter().collect();
    if assigned {
        let mut next = 100;
        record(
            w,
            FactPayload::VesselRegistrationCompleted {
                vessel: OTHER_VESSEL,
                owner: Owner::Character(OWNER),
                vessel_class: common::vessel_class().0,
                place: INNER,
                moored_at: OUTER,
                permanent_identity: "OTHER".into(),
                name: "Other".into(),
                flag: "test".into(),
                categories: common::vessel_class().1,
                systems: common::systems(|| {
                    next += 1;
                    EntityId(next)
                }),
                modules: Vec::new(),
                reason: common::reason(),
            },
        );
        record(
            w,
            FactPayload::VesselCrewMemberAssigned {
                vessel: OTHER_VESSEL,
                character: MEMBER,
                role: None,
                reason: common::reason(),
            },
        );
        let place = EntityId(17);
        record(
            w,
            FactPayload::PlaceCreationCompleted {
                place,
                enclosing_place: None,
                name: None,
                reason: common::reason(),
            },
        );
    }
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un lieu extérieur existant"
)]
fn valid(w: &mut KernelWorld) {
    setup(w, true, true, false);
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un lieu extérieur inexistant"
)]
fn unknown_place(w: &mut KernelWorld) {
    setup(w, false, true, false);
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés et un lieu intérieur libre"
)]
fn no_outer(w: &mut KernelWorld) {
    setup(w, false, true, false);
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, aucun membre, un lieu intérieur libre et un lieu extérieur existant"
)]
fn empty_crew(w: &mut KernelWorld) {
    setup(w, true, false, false);
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, un membre déjà affecté à un autre équipage, un lieu intérieur libre et un lieu extérieur existant"
)]
fn assigned_member(w: &mut KernelWorld) {
    setup(w, true, true, true);
}

#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un quai existant"
)]
#[given(
    "un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre, un quai et un lieu extérieur existants"
)]
fn valid_berth(w: &mut KernelWorld) {
    setup(w, true, true, false);
}

fn register(w: &mut KernelWorld, moored_at: Option<EntityId>, approximate_place: Option<EntityId>) {
    let mut next = 200;
    let payload = FactPayload::VesselRegistrationCompletedV2 {
        vessel: VESSEL,
        owner: Owner::Character(OWNER),
        vessel_class: common::vessel_class().0,
        place: if w.registration.members == [MEMBER] && w.kernel.vessel_at(INNER).is_some() {
            EntityId(17)
        } else {
            INNER
        },
        moored_at,
        approximate_place,
        permanent_identity: "TEST".into(),
        name: "Test".into(),
        flag: "test".into(),
        categories: common::vessel_class().1,
        systems: common::systems(|| {
            next += 1;
            EntityId(next)
        }),
        modules: Vec::new(),
        crew: CREW,
        crew_members: w.registration.members.clone(),
        reason: common::reason(),
    };
    w.registration.before = w.kernel.fact_log().len();
    w.registration.outcome = Some(w.kernel.record_world_fact(100, payload).map(|_| ()));
}

#[when("le vaisseau est créé sans amarrage avec ce lieu extérieur comme repère approximatif")]
fn with_outer(w: &mut KernelWorld) {
    register(w, None, Some(OUTER));
}

#[when("le vaisseau est créé sans amarrage ni repère approximatif")]
fn without_outer(w: &mut KernelWorld) {
    register(w, None, None);
}

#[when("le vaisseau est créé sans amarrage avec son lieu intérieur comme repère approximatif")]
fn with_inner(w: &mut KernelWorld) {
    register(w, None, Some(INNER));
}

#[when("le vaisseau est créé à ce quai")]
fn with_berth(w: &mut KernelWorld) {
    register(w, Some(OUTER), None);
}

#[when("le vaisseau est créé avec le quai et le repère approximatif")]
fn with_both(w: &mut KernelWorld) {
    register(w, Some(OUTER), Some(OUTER));
}

#[given("un vaisseau avec un repère approximatif")]
fn vessel_with_approximate_place(w: &mut KernelWorld) {
    setup(w, true, true, false);
    register(w, None, Some(OUTER));
    assert!(matches!(w.registration.outcome, Some(Ok(()))));
}

#[when("son repère approximatif est demandé")]
fn query_approximate_place(w: &mut KernelWorld) {
    w.facts_before_query = w.kernel.fact_log().len();
    w.registration.place_result = Some(w.kernel.approximate_place(VESSEL));
}

#[when("sa position précise est demandée")]
fn query_position(w: &mut KernelWorld) {
    w.facts_before_query = w.kernel.fact_log().len();
    w.registration.position_result = Some(w.kernel.vessel_position(VESSEL, 0));
}

#[then("le repère enregistré est retourné")]
fn approximate_place_returned(w: &mut KernelWorld) {
    assert_eq!(w.registration.place_result, Some(Some(OUTER)));
}

#[then("la demande est refusée avec un motif explicite")]
fn query_refused(w: &mut KernelWorld) {
    assert!(matches!(
        w.registration.position_result,
        Some(Err(FlightError::NotMoored))
    ));
}

#[then("le vaisseau est amarré à ce quai")]
fn moored(w: &mut KernelWorld) {
    assert!(matches!(w.registration.outcome, Some(Ok(()))));
    assert_eq!(w.kernel.moored_at(VESSEL), Some(OUTER));
}

#[then("son lieu intérieur est constitué par le vaisseau")]
fn constituted(w: &mut KernelWorld) {
    assert!(matches!(w.registration.outcome, Some(Ok(()))));
    assert_eq!(w.kernel.vessel_at(INNER), Some(VESSEL));
}

#[then("son repère approximatif est conservé")]
fn approximate(w: &mut KernelWorld) {
    assert_eq!(w.kernel.approximate_place(VESSEL), Some(OUTER));
}

#[then("l'équipage exploite le vaisseau dès sa création")]
fn crew(w: &mut KernelWorld) {
    assert_eq!(w.kernel.vessel_crew(VESSEL), Some(CREW));
}

#[then("aucun amarrage ni aucune trajectoire ne sont enregistrés pour le vaisseau")]
fn no_movement(w: &mut KernelWorld) {
    assert_eq!(w.kernel.moored_at(VESSEL), None);
    assert!(matches!(
        w.kernel.vessel_state(VESSEL),
        Err(FlightError::NotMoored)
    ));
}

#[then("la création du vaisseau est refusée avec un motif explicite")]
fn refused(w: &mut KernelWorld) {
    assert!(matches!(
        w.registration.outcome,
        Some(Err(SubmitError::Creation(_)))
    ));
    assert_eq!(w.kernel.fact_log().len(), w.registration.before);
}
