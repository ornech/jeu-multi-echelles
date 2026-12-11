use std::collections::BTreeMap;

use kernel::{DeclaredFact, Emitter, FactPayload, FactTypeDefinition, FieldKind, Kernel, TypeRef};

const ATTITUDE: &str = "relation.attitude.declared";
const MANIFESTATION: &str = "relation.manifested";

fn definition(name: &str, fields: &[&str]) -> FactPayload {
    FactPayload::FactTypeDefined(Box::new(FactTypeDefinition {
        name: name.into(),
        version: 1,
        emitters: vec![Emitter::WorldEngine],
        fields: fields
            .iter()
            .map(|field| ((*field).into(), FieldKind::Integer))
            .collect(),
        optional: Default::default(),
        variables: BTreeMap::new(),
    }))
}

fn declared(name: &str, fields: &[(&str, i64)]) -> FactPayload {
    FactPayload::Declared(DeclaredFact {
        fact: TypeRef {
            name: name.into(),
            version: 1,
        },
        fields: fields
            .iter()
            .map(|(field, value)| ((*field).into(), *value))
            .collect(),
    })
}

fn kernel_with_initial_attitude() -> Kernel {
    Kernel::from_genesis(
        "r1",
        vec![
            definition(ATTITUDE, &["source", "target", "level"]),
            definition(
                MANIFESTATION,
                &["source", "target", "kind", "place", "intensity"],
            ),
            declared(ATTITUDE, &[("source", 1), ("target", 2), ("level", 4)]),
        ],
    )
    .expect("initial relation")
}

#[test]
// RO-T01, RO-T02, RO-T03, RO-T04, RO-T07
fn initial_relations_are_replayed_and_manifestations_change_only_the_relation() {
    let mut kernel = kernel_with_initial_attitude();
    assert_eq!(
        kernel
            .relations()
            .attitude(kernel::EntityId(1), kernel::EntityId(2)),
        Some(4)
    );

    kernel
        .inject_source_fact(
            1,
            Emitter::WorldEngine,
            TypeRef {
                name: MANIFESTATION.into(),
                version: 1,
            },
            [
                ("source".into(), 1),
                ("target".into(), 2),
                ("kind".into(), 4),
                ("place".into(), 10),
                ("intensity".into(), 1),
            ]
            .into_iter()
            .collect(),
        )
        .expect("manifestation");

    assert_eq!(
        kernel
            .relations()
            .attitude(kernel::EntityId(1), kernel::EntityId(2)),
        Some(5)
    );
    assert_eq!(kernel.relations().manifestations().count(), 1);
    assert_eq!(
        kernel
            .relations()
            .attitudes()
            .find(|relation| relation.source == kernel::EntityId(1))
            .map(|relation| relation.level),
        Some(5)
    );
}

#[test]
// RO-T05, RO-T06
fn relation_state_survives_snapshot_restore_deterministically() {
    let mut kernel = kernel_with_initial_attitude();
    let snapshot = kernel.snapshot(0).expect("tick zero snapshot");
    let log = kernel.fact_log().clone();
    let head = log.head();
    let restored = Kernel::restore(&snapshot, log, head).expect("restore");

    assert_eq!(
        restored
            .relations()
            .attitude(kernel::EntityId(1), kernel::EntityId(2)),
        Some(4)
    );
    assert_eq!(restored.fact_log().head(), head);
    assert_eq!(restored.relations(), kernel.relations());
}

#[test]
// RO-T02
fn opposite_directions_remain_independent() {
    let kernel = Kernel::from_genesis(
        "r1",
        vec![
            definition(ATTITUDE, &["source", "target", "level"]),
            declared(ATTITUDE, &[("source", 1), ("target", 2), ("level", 4)]),
            declared(ATTITUDE, &[("source", 2), ("target", 1), ("level", 2)]),
        ],
    )
    .expect("relations");

    assert_eq!(
        kernel
            .relations()
            .attitude(kernel::EntityId(1), kernel::EntityId(2)),
        Some(4)
    );
    assert_eq!(
        kernel
            .relations()
            .attitude(kernel::EntityId(2), kernel::EntityId(1)),
        Some(2)
    );
}
