//! The zero state of a world, kernel side (`specs/noyau/genese-du-monde-de-depart.md`,
//! section 2, point 4): GE-T01, GE-T02, GE-T06 and GE-T07 on the small world of the flight
//! tests. The scenarios of `genese_du_monde.feature` check the same guarantees on the
//! starting world.

mod common;
mod flight_support;
mod market_support;

use flight_support::*;
use kernel::{
    CreationError, DockError, EntityId, FactPayload, Flight, FlightError, Kernel, KernelSnapshot,
    Owner, Payload, SubmitError, VesselState, ZeroObjectError, ZeroStateError,
};

/// A vessel of the zero state that holds near P1.
const HOLDER: u64 = 6;

/// The catalogue of the flight tests and the classes of the two vessels, without any object.
fn catalogue(holder_dockable: Option<bool>) -> Kernel {
    let mut kernel = Kernel::new("r1");
    common::record_catalog(&mut kernel, 0);
    let mut facts = catalogue_facts(SETUP);
    facts.extend(class_facts(AUBE, &[DRIVE, HOLD], None));
    facts.extend(class_facts(HOLDER, &[DRIVE, HOLD], holder_dockable));
    accept(&mut kernel, facts);
    record_types(&mut kernel, SETUP);
    kernel
}

/// The stations, the owner, AUBE at B1 with a full tank, HOLDER near P1.
fn zero_objects(holder_dockable: bool) -> Vec<FactPayload> {
    let mut objects = flight_support::objects();
    objects.extend(registration(AUBE, B1, &[DRIVE, HOLD]));
    objects.extend(registration(HOLDER, P1, &[DRIVE, HOLD]));
    objects.push(Flight::tank_filling(5, TANK));
    objects.push(Flight::holding(6, P1, holder_dockable));
    objects
}

fn imported() -> (Kernel, KernelSnapshot) {
    let mut kernel = catalogue(None);
    let snapshot = kernel
        .import_zero_state(zero_objects(true))
        .expect("the zero state enters");
    (kernel, snapshot)
}

#[test]
fn ge_t02_the_log_holds_the_definitions_then_one_checkpoint() {
    let before = catalogue(None).fact_log().len();
    let (kernel, _) = imported();
    let facts = kernel.fact_log().facts();
    assert_eq!(facts.len(), before + 1);
    assert!(facts.iter().all(|f| !f.payload().is_creation()));
    let checkpoints = facts
        .iter()
        .filter(|f| f.payload().as_checkpoint().is_some())
        .count();
    assert_eq!(checkpoints, 1);
    assert!(facts[before].payload().as_checkpoint().is_some());
    assert!(facts.iter().all(|f| f.tick() == 0));
}

#[test]
fn ge_t01_the_same_objects_give_the_same_fingerprint() {
    let (_, first) = imported();
    let (_, second) = imported();
    assert_eq!(first.state_hash(), second.state_hash());
    let mut other = catalogue(None);
    let mut objects = zero_objects(true);
    objects.pop();
    objects.push(Flight::holding(6, R1, true));
    let third = other
        .import_zero_state(objects)
        .expect("another zero state");
    assert_ne!(first.state_hash(), third.state_hash());
}

#[test]
fn the_zero_state_is_where_its_objects_say() {
    let (kernel, snapshot) = imported();
    assert_eq!(kernel.moored_at(EntityId(AUBE)), Some(id(B1)));
    assert_eq!(
        kernel.vessel_state(EntityId(HOLDER)),
        Ok(VesselState::Holding { station: id(P1) })
    );
    assert_eq!(kernel.moored_at(EntityId(HOLDER)), None);
    assert_eq!(kernel.fuel_on_board(EntityId(AUBE), 0), Ok(TANK));
    assert_eq!(kernel.location_of(OWNER), Some(id(B1)));
    assert!(kernel.verify_snapshot(&snapshot).is_ok());
}

#[test]
fn a_second_zero_state_is_refused() {
    let (mut kernel, _) = imported();
    let len = kernel.fact_log().len();
    let refusal = kernel
        .import_zero_state(zero_objects(true))
        .expect_err("already initialized");
    assert_eq!(refusal, ZeroStateError::AlreadyInitialized);
    assert_eq!(refusal.code(), Some("genesis.already_initialized"));
    assert_eq!(kernel.fact_log().len(), len);
}

#[test]
fn ge_t06_a_refused_object_leaves_the_kernel_as_it_was() {
    let mut kernel = catalogue(None);
    let len = kernel.fact_log().len();
    let mut objects = zero_objects(true);
    let unknown_owner = objects
        .iter_mut()
        .rev()
        .find_map(|o| match o {
            FactPayload::VesselRegistrationCompleted { owner, .. } => Some(owner),
            _ => None,
        })
        .expect("a registration");
    *unknown_owner = Owner::Character(EntityId(999_999));
    let refusal = kernel.import_zero_state(objects).expect_err("refused");
    assert!(
        matches!(refusal, ZeroStateError::Object { .. }),
        "{refusal:?}"
    );
    assert_eq!(kernel.fact_log().len(), len);
    assert_eq!(kernel.location_of(OWNER), None);
    assert_eq!(kernel.moored_at(EntityId(AUBE)), None);
    // Nothing was kept: the right zero state still enters.
    assert!(kernel.import_zero_state(zero_objects(true)).is_ok());
}

#[test]
fn a_class_that_cannot_dock_is_never_at_a_dock() {
    let mut kernel = catalogue(Some(false));
    let mut objects = zero_objects(false);
    objects.pop();
    let refusal = kernel.import_zero_state(objects).expect_err("refused");
    assert!(
        matches!(
            refusal,
            ZeroStateError::Object {
                cause: ZeroObjectError::Dock(DockError::ClassNotDockable),
                ..
            }
        ),
        "{refusal:?}"
    );
    let mut kernel = catalogue(Some(false));
    assert!(kernel.import_zero_state(zero_objects(false)).is_ok());
}

#[test]
fn ge_t07_a_vessel_of_the_zero_state_leaves_by_a_fact() {
    let (mut kernel, _) = imported();
    let checkpoint = kernel.fact_log().len();
    assert_eq!(
        program(&mut kernel, 1, AUBE, P1, 0),
        Err(SubmitError::Flight(FlightError::BadAcceleration))
    );
    assert_eq!(kernel.moored_at(EntityId(AUBE)), Some(id(B1)));
    program(&mut kernel, 1, AUBE, P1, LIMIT).expect("a departure");
    assert_eq!(kernel.moored_at(EntityId(AUBE)), None);
    assert!(matches!(
        kernel.vessel_state(EntityId(AUBE)),
        Ok(VesselState::InFlight { .. })
    ));
    let after: Vec<&str> = kernel.fact_log().facts()[checkpoint..]
        .iter()
        .map(|f| f.payload().fact_type())
        .collect();
    assert!(
        after.contains(&"vessel.destination.programmed"),
        "{after:?}"
    );
}

/// The control of a character by an account, as the zero state describes it.
fn control(character: EntityId, account: &str) -> FactPayload {
    FactPayload::CharacterControlAssigned {
        character,
        account: account.to_string(),
        reason: common::reason(),
    }
}

/// A second character at B1, besides OWNER.
const SECOND: EntityId = EntityId(5_006);

fn with_second(extra: Vec<FactPayload>) -> Vec<FactPayload> {
    let mut objects = zero_objects(true);
    objects.push(FactPayload::CharacterCreationCompleted {
        character: SECOND,
        name: "second".to_string(),
        place: EntityId(u64::try_from(B1).expect("an id")),
        reason: common::reason(),
    });
    objects.extend(extra);
    objects
}

fn refusal_of(objects: Vec<FactPayload>) -> ZeroObjectError {
    let mut kernel = catalogue(None);
    let len = kernel.fact_log().len();
    let refusal = kernel.import_zero_state(objects).expect_err("refused");
    assert_eq!(kernel.fact_log().len(), len);
    match refusal {
        ZeroStateError::Object { cause, .. } => cause,
        other => panic!("{other:?}"),
    }
}

/// SM-T06 (`specs/noyau/serveur-sur-le-monde-de-depart.md`): the zero state carries the
/// control of a character by an account, checked as the fact that describes it.
#[test]
fn sm_t06_the_zero_state_gives_a_character_to_an_account() {
    let mut kernel = catalogue(None);
    let len = kernel.fact_log().len();
    kernel
        .import_zero_state(with_second(vec![control(OWNER, "account-a")]))
        .expect("the zero state enters");
    assert_eq!(kernel.controlled_character("account-a"), Some(OWNER));
    assert_eq!(kernel.controlled_character("account-b"), None);
    // No fact is recorded for it: only the checkpoint follows the definitions.
    assert_eq!(kernel.fact_log().len(), len + 1);
}

#[test]
fn sm_t06_the_zero_state_refuses_a_control_of_an_unknown_character() {
    assert!(matches!(
        refusal_of(with_second(vec![control(EntityId(999_999), "account-a")])),
        ZeroObjectError::Creation(CreationError::UnknownEntity { .. })
    ));
}

#[test]
fn sm_t06_the_zero_state_refuses_two_accounts_for_one_character() {
    assert_eq!(
        refusal_of(with_second(vec![
            control(OWNER, "account-a"),
            control(OWNER, "account-b"),
        ])),
        ZeroObjectError::Creation(CreationError::CharacterAlreadyControlled)
    );
}

#[test]
fn sm_t06_the_zero_state_refuses_two_characters_for_one_account() {
    assert_eq!(
        refusal_of(with_second(vec![
            control(OWNER, "account-a"),
            control(SECOND, "account-a"),
        ])),
        ZeroObjectError::Creation(CreationError::AccountAlreadyControls)
    );
}
