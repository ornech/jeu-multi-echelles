//! Guard: in production (without `test-support`), no public function of the
//! kernel writes a world fact, except `from_genesis`, `submit_intent`,
//! `advance_to`, `advance_interactive_to` (deadlines of a flight between two
//! region ticks, specs/noyau/avance-du-monde.md, section 3.6) and the one-time
//! materialization of a place layout (specs/noyau/marche-au-lancement.md,
//! section 3.5).
//! Same principle as the literal guard (`guard.rs`): the source of `src` is
//! read as text; a public function is one declared `pub fn` (not
//! `pub(crate)`) and not gated by `#[cfg(feature = "test-support")]`.

const ALLOWED: [&str; 4] = [
    "from_genesis",
    "submit_intent",
    "advance_to",
    "advance_interactive_to",
];

/// What marks a write to the log of the kernel, directly or through a private writer
/// (white space removed: a chained call may span lines).
const WRITES: [&str; 9] = [
    "self.log.append",
    "record_creation",
    "record_definition",
    "record_component",
    "record_source",
    "record_population",
    "admit_and_record",
    "self.reach(",
    "self.apply_genesis(",
];

/// Source text up to its first `#[cfg(test)]`, comments removed.
fn code_of(text: &str) -> String {
    let end = text.find("#[cfg(test)]").unwrap_or(text.len());
    text[..end]
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Public production functions that write to the log, as `file: name`.
fn offending(files: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for (file, text) in files {
        let lines: Vec<String> = code_of(text).lines().map(str::to_string).collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(at) = line.find("pub fn ") else {
                continue;
            };
            let rest = &line[at + "pub fn ".len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // Attributes directly above (doc comments were removed).
            let gated = lines[..i]
                .iter()
                .rev()
                .map(|l| l.trim())
                .take_while(|l| l.starts_with("#[") || l.is_empty())
                .any(|l| l.contains("test-support"));
            // Body: from the signature to the matching closing brace.
            let mut depth = 0i32;
            let mut started = false;
            let mut body = String::new();
            'scan: for (n, l) in lines[i..].iter().enumerate() {
                let l = if n == 0 { &l[at..] } else { l.as_str() };
                body.push_str(l);
                body.push('\n');
                for c in l.chars() {
                    match c {
                        '{' => {
                            depth += 1;
                            started = true;
                        }
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if started && depth == 0 {
                        break 'scan;
                    }
                }
            }
            body.retain(|c| !c.is_whitespace());
            let materialization = file == "kernel.rs" && name == "materialize_place_layout";
            if !gated
                && !ALLOWED.contains(&name.as_str())
                && !materialization
                && WRITES.iter().any(|w| body.contains(w))
            {
                found.push(format!("{file}: {name}"));
            }
        }
    }
    found
}

#[test]
fn the_layout_exception_is_limited_to_its_kernel_entry() {
    let writer = "pub fn materialize_place_layout(&mut self) { self.log.append(1); }";
    assert!(offending(&[("kernel.rs".into(), writer.into())]).is_empty());
    assert_eq!(offending(&[("other.rs".into(), writer.into())]).len(), 1);
    let other = "pub fn materialize_other(&mut self) { self.log.append(1); }";
    assert_eq!(offending(&[("kernel.rs".into(), other.into())]).len(), 1);
}

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    std::fs::read_dir(dir)
        .expect("src is readable")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&p).unwrap())
        })
        .collect()
}

#[test]
fn only_genesis_and_intents_write_world_facts_in_production() {
    let found = offending(&sources());
    assert!(
        found.is_empty(),
        "public functions writing facts: {found:#?}"
    );
}

#[test]
fn the_write_guard_sees_the_allowed_functions() {
    // The guard must read the real source: both allowed writers are there.
    let text: String = sources().into_iter().map(|(_, t)| t).collect();
    for name in ALLOWED {
        assert!(
            text.contains(&format!("pub fn {name}(")),
            "{name} not found"
        );
    }
}

#[test]
fn the_write_guard_detects_a_public_writer() {
    let planted = "impl K { pub fn sneak(&mut self) { self.record_creation(0, p); } }";
    let files = vec![("planted.rs".to_string(), planted.to_string())];
    assert_eq!(offending(&files), vec!["planted.rs: sneak".to_string()]);
}

#[test]
fn the_write_guard_ignores_gated_crate_private_and_allowed_functions() {
    let text = "#[cfg(feature = \"test-support\")]\npub fn a(&mut self) { self.log.append(1); }\n\
                pub(crate) fn b(&mut self) { self.log.append(1); }\n\
                pub fn from_genesis(&mut self) { self.record_definition(0, p); }\n\
                pub fn reader(&self) { self.log.iter(); }\n";
    let files = vec![("x.rs".to_string(), text.to_string())];
    assert!(offending(&files).is_empty());
}
