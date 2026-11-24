//! PROVISIONAL(g1-storage): storage bench of gate G1, measure M12 ; exit: accepted decision on the
//! durable FactLog schema (specs/noyau/banc-g1-stockage.md). Measures, never concludes (BG-I5).

pub mod batching;
pub mod db;
pub mod facts;
pub mod grid;
pub mod m12;
pub mod pgconfig;
pub mod profile;
pub mod report;
pub mod runner;
pub mod sql;
pub mod storage;
pub mod verify;
