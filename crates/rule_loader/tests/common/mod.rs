//! Reference rule file of the tests: the import duty form, reduced. Test input, not world data.

pub const REFERENCE: &str = r#"
key = "reference_duty"
version = 1
entry_tick = 0
type = "consequence"
reads = ["mass", "rate", "product", "origin", "tariff_table"]
writes = ["duty"]
consumes = ["goods.flow.arrived@1"]
trigger = "goods.flow.arrived@1"

[source]
key = "test_source"
status = "DÉCISION DE CONCEPTION"

[[parameters]]
name = "per_mille"
value = 1000
unit = "per mille"
status = "DÉCISION DE CONCEPTION"
provisional = false

[[parameters]]
name = "evasion_share"
value = 200
unit = "per mille"
status = "CHOIX FICTIF"
provisional = false

[[parameters]]
name = "tariff_unit"
value = 100
unit = "kg"
status = "CHOIX FICTIF"
provisional = false

[[steps]]
name = "evaded"
expr = "floor_div(mass * evasion_share, per_mille)"

[[steps]]
name = "declared"
expr = "mass - evaded"

[[steps]]
name = "duty"
expr = "floor_div(declared * rate, tariff_unit)"

[[emissions]]
fact = "duty.assessed@1"
fields = { declared_mass = "declared", duty = "duty" }
"#;

/// Replaces exactly one occurrence, so that a test never runs on an unchanged file by mistake.
#[allow(dead_code)] // Used by the guarantee tests, not by the acceptance harness.
pub fn replace_once(file: &str, from: &str, to: &str) -> String {
    assert_eq!(file.matches(from).count(), 1, "ambiguous edit: {from}");
    file.replacen(from, to, 1)
}
