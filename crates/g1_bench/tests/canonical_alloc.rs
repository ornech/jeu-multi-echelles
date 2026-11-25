//! CD-T07 (`specs/noyau/canonicalisation-directe.md`): the direct writing
//! allocates less than the tree-based oracle, measured on a wide value.
//! Lives in the bench crate because the counting allocator needs `unsafe`,
//! which the kernel forbids (SD-I6).

use kernel::{to_canonical_bytes, to_value};
use serde::Serialize;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;

struct Counting;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        COUNT.with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations<R>(f: impl FnOnce() -> R) -> (usize, R) {
    let before = COUNT.with(Cell::get);
    let result = f();
    (COUNT.with(Cell::get) - before, result)
}

#[derive(Serialize)]
struct Entry {
    name: String,
    quantity: u64,
    tags: Vec<String>,
    parent: Option<u64>,
}

fn wide_value() -> BTreeMap<String, Entry> {
    (0..2000u64)
        .map(|i| {
            let entry = Entry {
                name: format!("entity-{i}"),
                quantity: i * 7,
                tags: vec!["a".to_string(), "b".to_string()],
                parent: (i % 2 == 0).then_some(i),
            };
            (format!("key-{i:05}"), entry)
        })
        .collect()
}

#[test]
fn cd_t07_the_direct_writing_allocates_less_than_the_tree() {
    let value = wide_value();
    let (direct, bytes) = allocations(|| to_canonical_bytes(&value).unwrap());
    let (tree, oracle) = allocations(|| to_value(&value).unwrap().to_bytes());
    assert_eq!(bytes, oracle);
    eprintln!("allocations: direct {direct}, tree {tree}");
    assert!(direct < tree, "direct {direct} must be below tree {tree}");
}
