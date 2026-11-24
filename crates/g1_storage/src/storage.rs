//! PROVISIONAL(g1-storage): what carries the PostgreSQL data directory (disk type, file system), each
//! value with its origin: read, declared in the profile, or unreadable, never silent (plan section 7) ;
//! exit: accepted decision on the durable FactLog schema. Pure parsing: the runner runs the commands.
use crate::profile::StorageDeclared;

/// Value of a profile field that the person has not filled in.
pub const NOT_DECLARED: &str = "not declared";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Read,
    Declared,
    Unreadable,
}

impl Origin {
    /// Wording of the report.
    pub fn label(self) -> &'static str {
        match self {
            Origin::Read => "relevé",
            Origin::Declared => "déclaré",
            Origin::Unreadable => "non lisible",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub value: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageInfo {
    pub disk_type: Field,
    pub filesystem: Field,
}

/// What the automatic reading found; `None` where it could not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub disk_type: Option<String>,
    pub filesystem: Option<String>,
}

fn field(read: &Option<String>, declared: &str) -> Field {
    if let Some(value) = read {
        return Field {
            value: value.clone(),
            origin: Origin::Read,
        };
    }
    if declared != NOT_DECLARED {
        return Field {
            value: declared.to_string(),
            origin: Origin::Declared,
        };
    }
    Field {
        value: Origin::Unreadable.label().to_string(),
        origin: Origin::Unreadable,
    }
}

/// Reading first, then the profile's declaration, otherwise "non lisible".
pub fn resolve(declared: &StorageDeclared, reading: &Reading) -> StorageInfo {
    StorageInfo {
        disk_type: field(&reading.disk_type, &declared.disk_type),
        filesystem: field(&reading.filesystem, &declared.filesystem),
    }
}

/// Device and file system from `df --output=source,fstype <path>`.
pub fn parse_df(output: &str) -> Option<(String, String)> {
    let line = output.lines().nth(1)?;
    let mut columns = line.split_whitespace();
    let device = columns.next()?;
    let filesystem = columns.next()?;
    Some((device.to_string(), filesystem.to_string()))
}

/// Disk type from the device name, else from `/sys/block/<disk>/queue/rotational`.
pub fn disk_type(device: &str, rotational: Option<&str>) -> Option<String> {
    if device.contains("nvme") {
        return Some("SSD NVMe".to_string());
    }
    match rotational.map(str::trim) {
        Some("0") => Some("SSD".to_string()),
        Some("1") => Some("HDD".to_string()),
        _ => None,
    }
}
