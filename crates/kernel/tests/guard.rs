//! Guard (C6): no catalogue identifier as a literal in `src`, tests excluded
//! (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`).
//! The identifiers are those of the test catalogue, read from its file: the
//! guard names none itself.

mod common;

use kernel::FactPayload;

/// Source text of a file up to its first `#[cfg(test)]`, comments removed.
fn code_of(text: &str) -> String {
    let end = text.find("#[cfg(test)]").unwrap_or(text.len());
    text[..end]
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// String literals of a source text (no escapes handled: none are expected).
fn literals_of(code: &str) -> Vec<String> {
    code.split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_string())
        .collect()
}

fn catalogue_identifiers() -> Vec<String> {
    let mut ids = Vec::new();
    for p in common::definitions() {
        match p {
            FactPayload::VesselSystemDefined {
                onboard_system,
                sort,
                ..
            } => {
                ids.push(onboard_system);
                ids.push(sort);
            }
            FactPayload::VesselModuleDefined { module, .. } => ids.push(module),
            FactPayload::VesselClassDefined { vessel_class, .. } => ids.push(vessel_class),
            FactPayload::RobotModelDefined { robot_model, .. } => ids.push(robot_model),
            FactPayload::RobotModelVersionDefined {
                model_version,
                protocol,
                ..
            } => {
                ids.push(model_version);
                for l in protocol {
                    ids.push(l.message_id);
                    ids.push(l.category);
                }
            }
            FactPayload::LogbookEntryCategoryDefined { category, .. } => ids.push(category),
            FactPayload::InterfaceTypeDefined { interface_type, .. } => ids.push(interface_type),
            FactPayload::WorldCreationReasonDefined {
                creation_reason, ..
            } if creation_reason != kernel::BOOTSTRAP_REASON => ids.push(creation_reason),
            _ => {}
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

fn offending(files: &[(String, String)], ids: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for (name, text) in files {
        // A declared fact field is protocol vocabulary, not a catalogue value.
        // Only the checked declaration is exempt: other uses of the same string
        // (including in this very file) are still examined.
        let code = code_of(text);
        let code = if name == "door_maintenance.rs" {
            code.lines()
                .filter(|line| line.trim() != r#"pub(crate) const DOOR_FIELD: &str = "door";"#)
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            code
        };
        for lit in literals_of(&code) {
            if ids.contains(&lit) {
                found.push(format!("{name}: \"{lit}\""));
            }
        }
    }
    found
}

#[test]
fn c6_the_door_field_exception_is_only_for_a_schema_key_declaration() {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../schemas/facts/door.control.destroyed.v1.schema.json"
    ))
    .expect("the door fact schema");
    assert_eq!(schema["properties"]["door"]["type"], "integer");
    let ids = vec!["door".to_string()];
    let declaration = r#"pub(crate) const DOOR_FIELD: &str = "door";"#;
    let file = |text: &str| ("door_maintenance.rs".to_string(), text.to_string());
    assert!(offending(&[file(declaration)], &ids).is_empty());
    assert_eq!(
        offending(
            &[file(&format!(
                "{declaration}\nfn id() -> &'static str {{ \"door\" }}"
            ))],
            &ids
        ),
        ["door_maintenance.rs: \"door\""]
    );
    assert_eq!(
        offending(&[("other.rs".into(), declaration.into())], &ids).len(),
        1
    );
}

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("src is readable") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            files.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    files
}

#[test]
fn c6_no_catalogue_literal_in_the_kernel_source() {
    let ids = catalogue_identifiers();
    assert!(ids.len() > 10, "the guard must know the catalogue");
    let found = offending(&sources(), &ids);
    assert!(found.is_empty(), "catalogue literals in src: {found:#?}");
}

#[test]
fn c6_the_guard_detects_a_literal() {
    let ids = catalogue_identifiers();
    let planted = format!("fn f() -> &'static str {{ \"{}\" }}", ids[0]);
    let files = vec![("planted.rs".to_string(), planted)];
    assert_eq!(offending(&files, &ids).len(), 1);
}

#[test]
fn c6_comments_and_test_modules_are_ignored() {
    let ids = catalogue_identifiers();
    let text = format!(
        "// \"{0}\"\nfn f() {{}}\n#[cfg(test)]\nmod t {{ const X: &str = \"{0}\"; }}",
        ids[0]
    );
    assert!(offending(&[("x.rs".to_string(), text)], &ids).is_empty());
}
