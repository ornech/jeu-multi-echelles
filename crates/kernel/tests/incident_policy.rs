use kernel::{IncidentContext, IncidentObservation, assess_injury};

fn places() -> Vec<IncidentContext> {
    serde_json::from_str(include_str!("../../../data/incident_places.json"))
        .expect("valid incident place fixtures")
}

#[test]
fn same_injury_has_three_local_responses() {
    let places = places();
    assert_eq!(places.len(), 3);
    let observation = IncidentObservation {
        camera_saw_injury: true,
        witness_saw_injury: true,
        attacker_identified: true,
    };
    let outcomes: Vec<_> = places
        .iter()
        .map(|p| assess_injury(p, observation))
        .collect();

    assert!(!outcomes[0].alarm);
    assert_eq!(
        outcomes[0].mobilized_actor.as_deref(),
        Some("patrouille-de-lagrange-essai")
    );
    assert_eq!(
        outcomes[0].informed_public.as_deref(),
        Some("habitants-de-lagrange-essai")
    );

    assert!(!outcomes[1].alarm);
    assert_eq!(
        outcomes[1].mobilized_actor.as_deref(),
        Some("proches-de-la-victime-essai")
    );
    assert_eq!(
        outcomes[1].informed_public.as_deref(),
        Some("clan-pirate-essai")
    );

    assert!(outcomes[2].alarm);
    assert_eq!(
        outcomes[2].mobilized_actor.as_deref(),
        Some("securite-du-secteur-essai")
    );
    assert_eq!(
        outcomes[2].informed_public.as_deref(),
        Some("personnel-du-secteur-essai")
    );
}

#[test]
fn unseen_or_unidentified_injury_does_not_accuse_anyone() {
    for place in places() {
        for observation in [
            IncidentObservation {
                camera_saw_injury: false,
                witness_saw_injury: false,
                attacker_identified: true,
            },
            IncidentObservation {
                camera_saw_injury: true,
                witness_saw_injury: true,
                attacker_identified: false,
            },
        ] {
            let result = assess_injury(&place, observation);
            if !observation.camera_saw_injury && !observation.witness_saw_injury {
                assert!(result.mobilized_actor.is_none(), "{}", place.place);
            }
            assert!(result.informed_public.is_none(), "{}", place.place);
        }
    }
}

#[test]
fn disabled_camera_does_not_sound_alarm() {
    let mut place = places().remove(2);
    place.camera_active = false;
    let result = assess_injury(
        &place,
        IncidentObservation {
            camera_saw_injury: true,
            witness_saw_injury: false,
            attacker_identified: true,
        },
    );
    assert!(!result.alarm);
    assert!(result.mobilized_actor.is_none());
}
