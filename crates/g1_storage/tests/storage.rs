//! PROVISIONAL(g1-storage): what carries the PostgreSQL data directory: disk type, file system,
//! each value with its origin (reply Q-P1 of 2026-11-24, plan section 7). Pure parsing: the commands
//! themselves are run by the runner.
use g1_storage::profile::StorageDeclared;
use g1_storage::storage::{NOT_DECLARED, Origin, Reading, disk_type, parse_df, resolve};

fn declared(disk: &str, fs: &str) -> StorageDeclared {
    StorageDeclared {
        disk_type: disk.into(),
        filesystem: fs.into(),
    }
}

fn nothing() -> Reading {
    Reading {
        disk_type: None,
        filesystem: None,
    }
}

#[test]
fn the_origins_are_named_in_french_in_the_report() {
    assert_eq!(Origin::Read.label(), "relevé");
    assert_eq!(Origin::Declared.label(), "déclaré");
    assert_eq!(Origin::Unreadable.label(), "non lisible");
}

#[test]
fn a_value_read_wins_over_a_declared_one() {
    let reading = Reading {
        disk_type: Some("SSD".into()),
        filesystem: Some("ext4".into()),
    };
    let info = resolve(&declared("HDD", "ntfs"), &reading);
    assert_eq!(info.disk_type.value, "SSD");
    assert_eq!(info.disk_type.origin, Origin::Read);
    assert_eq!(info.filesystem.value, "ext4");
}

#[test]
fn what_cannot_be_read_falls_back_to_the_profile_and_says_so() {
    let info = resolve(&declared("SSD NVMe", "ext4"), &nothing());
    assert_eq!(info.disk_type.value, "SSD NVMe");
    assert_eq!(info.disk_type.origin, Origin::Declared);
    assert_eq!(info.filesystem.origin, Origin::Declared);
}

#[test]
fn neither_read_nor_declared_is_marked_unreadable_never_silent() {
    let info = resolve(&declared(NOT_DECLARED, NOT_DECLARED), &nothing());
    for field in [&info.disk_type, &info.filesystem] {
        assert_eq!(field.origin, Origin::Unreadable);
        assert_eq!(field.value, "non lisible");
    }
}

#[test]
fn each_field_is_resolved_on_its_own() {
    let reading = Reading {
        disk_type: None,
        filesystem: Some("xfs".into()),
    };
    let info = resolve(&declared("SSD", NOT_DECLARED), &reading);
    assert_eq!(info.disk_type.origin, Origin::Declared);
    assert_eq!(info.filesystem.origin, Origin::Read);
}

#[test]
fn df_output_gives_the_device_and_the_file_system() {
    let output = "Filesystem     Type\n/dev/nvme0n1p2 ext4\n";
    assert_eq!(
        parse_df(output),
        Some(("/dev/nvme0n1p2".to_string(), "ext4".to_string()))
    );
}

#[test]
fn a_df_output_without_a_data_line_gives_nothing() {
    assert_eq!(parse_df(""), None);
    assert_eq!(parse_df("Filesystem     Type\n"), None);
    assert_eq!(parse_df("Filesystem     Type\n/dev/sda1\n"), None);
}

#[test]
fn the_disk_type_comes_from_the_device_name_then_the_rotational_flag() {
    assert_eq!(disk_type("/dev/nvme0n1p2", None), Some("SSD NVMe".into()));
    assert_eq!(disk_type("/dev/sda1", Some("0\n")), Some("SSD".into()));
    assert_eq!(disk_type("/dev/sda1", Some("1\n")), Some("HDD".into()));
    assert_eq!(disk_type("/dev/sda1", None), None);
    assert_eq!(disk_type("/dev/sda1", Some("x")), None);
    assert_eq!(disk_type("overlay", None), None);
}
