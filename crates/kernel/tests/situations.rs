use kernel::{ContractStatus, DeliveryContract, DeliveryContracts, EntityId};

const CHARACTER: EntityId = EntityId(1);
const VESSEL: EntityId = EntityId(2);
const CONTAINER: EntityId = EntityId(3);
const CONTRACT: EntityId = EntityId(4);
const OFFER: EntityId = EntityId(5);
const DESTINATION: EntityId = EntityId(6);

fn available_contracts() -> DeliveryContracts {
    let mut contracts = DeliveryContracts::default();
    contracts
        .declare(DeliveryContract {
            contract: CONTRACT,
            offer_station: OFFER,
            destination: DESTINATION,
            good: 10,
            quantity: 100,
            payment: 500,
            accepted_by: None,
            vessel: None,
            container: None,
            status: ContractStatus::Available,
        })
        .expect("contract");
    contracts
}

#[test]
// SI-T04, SI-T05, SI-T08
fn a_situation_action_reuses_delivery_state_and_its_consequence() {
    let mut contracts = available_contracts();
    assert_eq!(contracts.local_contracts(OFFER).count(), 1);
    contracts
        .accept(CONTRACT, CHARACTER, VESSEL, CONTAINER, OFFER, true)
        .expect("accepted action");
    let accepted = contracts
        .local_contracts(OFFER)
        .find(|contract| contract.contract == CONTRACT)
        .expect("accepted contract");
    assert_eq!(accepted.status, ContractStatus::Accepted);
    assert_eq!(accepted.accepted_by, Some(CHARACTER));
    assert_eq!(accepted.vessel, Some(VESSEL));
    assert_eq!(accepted.container, Some(CONTAINER));
}

#[test]
// SI-T06
fn a_situation_action_refused_by_a_constraint_leaves_state_unchanged() {
    let mut contracts = available_contracts();
    assert_eq!(
        contracts.accept(CONTRACT, CHARACTER, VESSEL, CONTAINER, OFFER, false),
        Err(kernel::DeliveryError::NotDocked)
    );
    let unchanged = contracts
        .local_contracts(OFFER)
        .find(|contract| contract.contract == CONTRACT)
        .expect("contract");
    assert_eq!(unchanged.status, ContractStatus::Available);
    assert_eq!(unchanged.accepted_by, None);
}
