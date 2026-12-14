use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use kernel::{Kernel, KernelSnapshot, WorldTime};
use server::persistence::Store;

fn zero_state() -> (Kernel, KernelSnapshot) {
    let mut kernel = Kernel::new("r1");
    let snapshot = kernel.import_zero_state(Vec::new()).expect("zero state");
    (kernel, snapshot)
}

fn state_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "sillage-persistence-{}-{nonce}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn saved_fact_log_resumes_and_reset_returns_to_t0() {
    let (zero, snapshot) = zero_state();
    let state = state_dir();
    let (store, _, _) = Store::open(&state, zero.clone(), &snapshot).expect("first run");
    let mut log = zero.fact_log().clone();
    log.checkpoint(3, WorldTime(0), snapshot.state_hash())
        .expect("later fact");
    let head = log.head();
    store.save(&log, None).expect("durable fact");
    assert!(
        matches!(Store::open(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_in_use")
    );
    assert!(
        matches!(Store::reset(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_in_use")
    );
    drop(store);

    let (store, resumed, tick) = Store::open(&state, zero.clone(), &snapshot).expect("resume");
    assert_eq!(tick, 3);
    assert_eq!(resumed.fact_log().head(), head);
    store
        .save(resumed.fact_log(), Some(10))
        .expect("clean stop");
    drop(store);
    let (store, resumed, tick) =
        Store::open(&state, zero.clone(), &snapshot).expect("clean resume");
    assert_eq!(tick, 10);
    store
        .save(resumed.fact_log(), None)
        .expect("crash after write");
    drop(store);
    let (store, _, tick) = Store::open(&state, zero.clone(), &snapshot).expect("crash resume");
    assert_eq!(tick, 3);
    drop(store);

    let current = state.join("current.json");
    let original = std::fs::read(&current).expect("saved run");
    let mut damaged: serde_json::Value = serde_json::from_slice(&original).expect("run JSON");
    damaged["head"] = serde_json::json!("00".repeat(32));
    std::fs::write(&current, serde_json::to_vec(&damaged).expect("JSON")).expect("damage");
    assert!(
        matches!(Store::open(&state, zero.clone(), &snapshot), Err(error) if error == "world.persistence_head")
    );
    std::fs::write(&current, original).expect("restore saved run");
    assert_eq!(
        Store::reset(&state, zero.clone(), &snapshot).expect("reset"),
        2
    );
    assert!(state.join("archives/run-1.json").exists());
    let (store, fresh, tick) = Store::open(&state, zero.clone(), &snapshot).expect("new run");
    assert_eq!(store.run_id(), 2);
    assert_eq!(tick, 0);
    assert_eq!(fresh.fact_log().head(), zero.fact_log().head());
    drop(store);

    let mut next: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&current).expect("new run")).expect("JSON");
    next["run"] = serde_json::json!(3);
    std::fs::write(
        state.join("reset-next.json"),
        serde_json::to_vec(&next).expect("JSON"),
    )
    .expect("staged reset");
    std::fs::rename(&current, state.join("archives/run-2.json")).expect("archived old run");
    let (store, _, tick) = Store::open(&state, zero.clone(), &snapshot).expect("recover reset");
    assert_eq!(store.run_id(), 3);
    assert_eq!(tick, 0);
    drop(store);
    std::fs::remove_file(state.join("current.json")).expect("simulate lost current run");
    assert!(
        matches!(Store::open(&state, zero, &snapshot), Err(error) if error == "world.persistence_missing")
    );
    std::fs::remove_dir_all(state).expect("remove test state");
}
