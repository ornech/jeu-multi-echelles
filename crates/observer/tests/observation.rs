//! Acceptance tests of the observation tool (`specs/noyau/outil-observation.md`, section 5),
//! on the reference world.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use kernel::{Intent, IntentBody, Kernel};
use observer::{Page, REGION, observe, parse};
use po_catalog::Catalog;
use serde_json::{Value, json};

const FRENCH: &str = include_str!("../../../locale/fr.po");
const DATA_DIRECTORIES: [&str; 6] = [
    "data/catalogue",
    "data/monde-reference",
    "schemas/tables",
    "schemas/parametres",
    "schemas/facts",
    "regles",
];

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn reference_world() -> Kernel {
    world::load(REGION, &world::Layout::under(&repository())).expect("the reference world loads")
}

fn intention(tick: u64, character: u64, id: &str, logbook: u64, category: &str) -> Value {
    json!({
        "tick": tick,
        "character": character,
        "intent_id": id,
        "intent": {
            "type": "logbook.entry.add",
            "type_version": 1,
            "payload": {
                "logbook": logbook,
                "category": category,
                "claim": {
                    "type": "vessel.departure.occurred",
                    "params": { "vessel": 5, "base": "B1" }
                }
            }
        }
    })
}

/// Acceptances and refusals interleaved: Alma (3) holds logbook 6, Gabriel (4) does not, and
/// neither character 99 nor logbook 99 exists.
fn mixed() -> Vec<Value> {
    vec![
        intention(1, 3, "a1", 6, "navigation"),
        intention(1, 4, "g1", 6, "navigation"),
        intention(1, 3, "a2", 6, "navigation"),
        intention(2, 99, "x1", 6, "navigation"),
        intention(3, 3, "a3", 99, "navigation"),
        intention(3, 3, "a4", 6, "unknown"),
        intention(4, 3, "a5", 6, "navigation"),
    ]
}

fn text(list: &[Value]) -> String {
    Value::Array(list.to_vec()).to_string()
}

fn page(list: &[Value], catalog: &Catalog) -> Page {
    let intentions = parse(&text(list)).expect("a valid list");
    observe(reference_world(), &intentions, catalog)
}

/// The oracle: the same intentions submitted straight to the kernel. Returns the kernel and, for
/// each intention, the rejection reason or `None` when it is accepted.
fn submitted(list: &[Value]) -> (Kernel, Vec<Option<&'static str>>) {
    let mut kernel = reference_world();
    let outcomes = parse(&text(list))
        .expect("a valid list")
        .into_iter()
        .map(|i| {
            let intent = Intent {
                intent_id: format!("{}:{}", i.character.0, i.intent_id),
                character: i.character,
                session_character: i.character,
                body: IntentBody::LogbookEntryAdd {
                    logbook: i.logbook,
                    category: i.category,
                    claim: i.claim,
                },
            };
            kernel
                .submit_intent(i.tick, &intent)
                .err()
                .map(|r| r.reason())
        })
        .collect();
    (kernel, outcomes)
}

fn fact_ids(kernel: &Kernel) -> Vec<String> {
    kernel
        .fact_log()
        .iter()
        .map(|f| f.id().to_owned())
        .collect()
}

/// The values of an attribute, in document order.
fn attributes<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    html.split(&format!(" {name}=\""))
        .skip(1)
        .map(|rest| rest.split('"').next().expect("a closed attribute"))
        .collect()
}

/// The genesis part and the timeline part of a page.
fn halves(html: &str) -> (&str, &str) {
    let first = html.find("data-intent=").unwrap_or(html.len());
    let start = html[..first]
        .rfind("<section>")
        .expect("the timeline section");
    html.split_at(start)
}

/// The elements of the timeline, one per intention.
fn timeline_items(html: &str) -> Vec<&str> {
    halves(html).1.split("<li data-intent=").skip(1).collect()
}

fn sentence(catalog: &Catalog, id: &str) -> String {
    catalog
        .get(id)
        .expect("a translated identifier")
        .replace('\'', "&#39;")
}

// OBS-T01 (OBS-I2, and section 6: an entity without a name).
#[test]
fn every_fact_and_every_intention_appear_once_in_order() {
    let list = mixed();
    let (kernel, outcomes) = submitted(&list);
    let log = fact_ids(&kernel);
    let genesis = fact_ids(&reference_world()).len();
    let html = page(&list, &Catalog::french()).html;

    let mut shown = attributes(&html, "data-fact");
    shown.sort_unstable();
    let mut expected: Vec<&str> = log.iter().map(String::as_str).collect();
    expected.sort_unstable();
    assert_eq!(shown, expected);

    let position = |id: &str| log.iter().position(|f| f == id).expect("a logged fact");
    let (initial, timeline) = halves(&html);
    let groups: Vec<&str> = initial.split("<details>").skip(1).collect();
    assert!(!groups.is_empty());
    assert!(!initial.contains("<details open"));
    let mut types = BTreeSet::new();
    for group in groups {
        let positions: Vec<usize> = attributes(group, "data-fact")
            .into_iter()
            .map(position)
            .collect();
        assert!(positions.is_sorted());
        assert!(positions.iter().all(|p| *p < genesis));
        let in_group: BTreeSet<&str> = positions
            .iter()
            .map(|p| kernel.fact_log().facts()[*p].fact_type())
            .collect();
        assert_eq!(in_group.len(), 1);
        let fact_type = in_group.into_iter().next().expect("one type");
        assert!(types.insert(fact_type), "two groups for {fact_type}");
    }

    let in_timeline: Vec<usize> = attributes(timeline, "data-fact")
        .into_iter()
        .map(position)
        .collect();
    assert_eq!(in_timeline, (genesis..log.len()).collect::<Vec<_>>());

    let ranks: Vec<String> = (1..=list.len()).map(|i| i.to_string()).collect();
    assert_eq!(attributes(&html, "data-intent"), ranks);
    for (item, outcome) in timeline_items(&html).into_iter().zip(&outcomes) {
        assert_eq!(item.contains("data-fact="), outcome.is_none());
    }

    let catalog = Catalog::french();
    let alma = catalog.render(
        "observer.entity.named",
        &[("name", "Alma".to_owned()), ("id", "3".to_owned())],
    );
    let logbook = catalog.render("observer.entity.unnamed", &[("id", "6".to_owned())]);
    assert!(html.contains(&alma.text));
    assert!(html.contains(&logbook.text));
}

// OBS-T02 (OBS-I2, section 6: unknown character or logbook).
#[test]
fn a_refused_intention_adds_no_fact_and_shows_its_reason() {
    let catalog = Catalog::french();
    let list = mixed();
    let (_, outcomes) = submitted(&list);
    let html = page(&list, &catalog).html;
    let accepted = outcomes.iter().filter(|o| o.is_none()).count();
    assert_eq!(accepted, 3);
    assert_eq!(
        attributes(&html, "data-fact").len(),
        fact_ids(&reference_world()).len() + accepted
    );
    for (item, outcome) in timeline_items(&html).into_iter().zip(outcomes) {
        if let Some(reason) = outcome {
            assert!(item.contains(&sentence(&catalog, reason)), "{item}");
            assert!(item.contains("<code>logbook.entry.add</code>"));
        }
    }
    for (id, count) in [
        ("observer.summary.accepted", accepted),
        ("observer.summary.refused", list.len() - accepted),
    ] {
        let line = catalog.render(id, &[("count", count.to_string())]);
        assert!(html.contains(&line.text.replace('\'', "&#39;")));
    }
}

/// The directory of one test, removed afterwards: the documentation checker reads every JSON
/// file under the repository, the damaged ones written here included.
struct Workspace(PathBuf);

impl Deref for Workspace {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // A failure to clean up must not hide the result of the test.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fresh directory for one test.
fn workspace(name: &str) -> Workspace {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the previous run is removed");
    }
    std::fs::create_dir_all(&root).expect("a test directory");
    Workspace(root)
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("a readable directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("a copy");
        }
    }
}

fn copy_data(to: &Path) {
    for directory in DATA_DIRECTORIES {
        copy(&repository().join(directory), &to.join(directory));
    }
}

/// Every file under `root`, with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(root).expect("a readable directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = std::fs::read(&path).expect("a readable file");
            found.insert(path, bytes);
        }
    }
    found
}

fn command(data: &Path, intents: &Path, out: &Path) -> Output {
    command_with(data, intents, out, &["--from-files"])
}

fn command_with(data: &Path, intents: &Path, out: &Path, origin: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_observer"))
        .args(origin)
        .arg("--data")
        .arg(data)
        .arg("--intents")
        .arg(intents)
        .arg("--out")
        .arg(out)
        .output()
        .expect("the tool starts")
}

// OBS-T03 (OBS-I3): neither the paths nor the moment of the run change the page.
#[test]
fn the_same_inputs_give_the_same_page() {
    let pages: Vec<Vec<u8>> = ["first", "second"]
        .into_iter()
        .map(|run| {
            let root = workspace(&format!("t03_{run}"));
            copy_data(&root);
            let intents = root.join(format!("{run}.json"));
            std::fs::write(&intents, text(&mixed())).expect("the list");
            let out = root.join(format!("{run}.html"));
            assert!(command(&root, &intents, &out).status.success());
            std::fs::read(out).expect("the page")
        })
        .collect();
    assert_eq!(pages[0], pages[1]);
}

// OBS-T04 (OBS-I1): the requested page is the only file written.
#[test]
fn only_the_requested_page_is_written() {
    let root = workspace("t04");
    copy_data(&root);
    let intents = root.join("intents.json");
    std::fs::write(&intents, text(&mixed())).expect("the list");
    let out = root.join("page.html");
    std::fs::write(&out, "previous page").expect("a page to replace");
    let mut before = files(&root);
    assert!(command(&root, &intents, &out).status.success());
    let mut after = files(&root);
    assert_ne!(before.remove(&out), after.remove(&out));
    assert_eq!(before, after);
}

fn placeholders(template: &str) -> Vec<&str> {
    template
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect()
}

/// The shipped identifiers, every sentence reduced to a marker around its placeholders: any
/// other text of the page does not come from the catalogue.
fn tagged() -> Catalog {
    const MARK: &str = "\u{2039}\u{203a}";
    let french = Catalog::french();
    let mut po = String::new();
    for line in FRENCH.lines() {
        let Some(id) = line
            .strip_prefix("msgid \"")
            .and_then(|rest| rest.strip_suffix('"'))
            .filter(|id| !id.is_empty())
        else {
            continue;
        };
        let template = french.get(id).expect("a shipped sentence");
        let mut tagged = MARK.to_owned();
        for name in placeholders(template) {
            tagged.push_str(&format!("{{{name}}}{MARK}"));
        }
        po.push_str(&format!("msgid \"{id}\"\nmsgstr \"{tagged}\"\n\n"));
    }
    Catalog::parse(&po).expect("a valid catalogue")
}

fn keys_and_strings(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => {
            found.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|i| keys_and_strings(i, found)),
        Value::Object(fields) => {
            for (name, inner) in fields {
                found.insert(name.clone());
                keys_and_strings(inner, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// The text between the markup, the style sheet excluded.
fn visible_text(html: &str) -> Vec<String> {
    let (head, rest) = html.split_once("<style>").expect("a style sheet");
    let (_, tail) = rest.split_once("</style>").expect("a closed style sheet");
    format!("{head}{tail}")
        .split('<')
        .filter_map(|chunk| chunk.split_once('>').map(|(_, text)| text.to_owned()))
        .collect()
}

// OBS-T05 (A12, OBS-I4).
#[test]
fn every_text_comes_from_the_catalogue_or_is_data_or_an_identifier() {
    let list = mixed();
    let (kernel, _) = submitted(&list);
    let mut allowed = BTreeSet::from([REGION.to_owned(), "logbook.entry.add".to_owned()]);
    for fact in kernel.fact_log().iter() {
        allowed.insert(fact.fact_type().to_owned());
        allowed.insert(format!("fact.{}", fact.fact_type()));
        let payload = serde_json::to_value(fact.payload()).expect("a payload");
        keys_and_strings(&payload, &mut allowed);
    }
    let html = page(&list, &tagged()).html;
    let mut markers = 0;
    for node in visible_text(&html) {
        markers += node.matches('\u{2039}').count();
        for piece in node.split(['\u{2039}', '\u{203a}']) {
            let piece = piece.trim();
            let digits = piece.chars().all(|c| c.is_ascii_digit());
            assert!(
                digits || allowed.contains(piece),
                "text outside the catalogue: {piece:?}"
            );
        }
    }
    assert!(markers > 0);
}

// OBS-T06 (OBS-I5).
#[test]
fn inserted_data_is_escaped_and_the_page_is_inert() {
    let mut hostile = intention(1, 3, "a1", 6, "navigation");
    hostile["intent"]["payload"]["claim"]["params"]["base"] = json!("<script>alert(1)</script>");
    let html = page(&[hostile], &Catalog::french()).html;
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    for forbidden in ["<script", "http", "src=", "href=", "url(", "@import"] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
}

// OBS-T07 (OBS-I6).
#[test]
fn no_fact_is_omitted_for_lack_of_translation() {
    let list = mixed();
    let (kernel, _) = submitted(&list);
    let empty = Catalog::parse("").expect("an empty catalogue");
    let page_without_texts = page(&list, &empty);
    let html = &page_without_texts.html;
    let mut shown = attributes(html, "data-fact");
    shown.sort_unstable();
    let mut expected = fact_ids(&kernel);
    expected.sort_unstable();
    assert_eq!(shown, expected);
    for fact in kernel.fact_log().iter() {
        let id = format!("fact.{}", fact.fact_type());
        assert!(html.contains(&format!("<code>{id}</code>")), "{id}");
        assert!(page_without_texts.missing.contains(&id), "{id}");
    }
    // The parameters follow the identifier.
    assert!(html.contains("<dt><code>base</code></dt>\n<dd>B1</dd>"));
    assert!(page_without_texts.missing.is_sorted());

    // A claimed type without a sentence keeps its identifier and parameters.
    let partial = FRENCH.replace(
        "msgid \"fact.vessel.departure.occurred\"",
        "msgid \"unused\"",
    );
    let partial = Catalog::parse(&partial).expect("a valid catalogue");
    let claimed = page(&[intention(1, 3, "a1", 6, "navigation")], &partial);
    let timeline = halves(&claimed.html).1;
    assert!(timeline.contains("<code>fact.vessel.departure.occurred</code>"));
    assert!(timeline.contains("<dt><code>base</code></dt>\n<dd>B1</dd>"));
    assert!(
        claimed
            .missing
            .contains(&"fact.vessel.departure.occurred".to_owned())
    );

    // The command reports the missing identifiers on the error output.
    let root = workspace("t07");
    let intents = root.join("intents.json");
    std::fs::write(&intents, "[]").expect("the list");
    let output = command(&repository(), &intents, &root.join("page.html"));
    assert!(output.status.success());
    let warning = Catalog::french().render(
        "observer.warning.missing_translation",
        &[("id", "fact.asteroid.defined".to_owned())],
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains(&warning.text));
}

// Section 3.2: a fact type is shown by its sentence as soon as one is written, and a character
// entry is announced as an unverified claim.
#[test]
fn a_fact_type_with_a_sentence_is_shown_by_it() {
    let catalog = Catalog::french();
    let html = page(&[intention(1, 3, "a1", 6, "navigation")], &catalog).html;
    let claim = catalog.render(
        "fact.vessel.departure.occurred",
        &[("vessel", "Aube (5)".to_owned()), ("base", "B1".to_owned())],
    );
    assert!(halves(&html).1.contains(&claim.text));
    assert!(html.contains(&sentence(&catalog, "observer.note.claim")));

    let added = format!(
        "{FRENCH}\nmsgid \"fact.interface.type.defined\"\nmsgstr \"Interface {{interface_type}}.\"\n"
    );
    let added = Catalog::parse(&added).expect("a valid catalogue");
    let html = page(&[], &added).html;
    assert!(html.contains("Interface door."));
    assert!(!html.contains("<code>fact.interface.type.defined</code>"));
}

/// Runs the command on a list that must be refused and checks the message and the absence of
/// a page.
fn assert_refused(root: &Path, data: &Path, list: &str, expected: &str) {
    let intents = root.join("intents.json");
    std::fs::write(&intents, list).expect("the list");
    let out = root.join("page.html");
    let output = command(data, &intents, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "accepted: {list}");
    assert_eq!(stderr.trim_end(), expected.trim_end(), "{list}");
    assert!(!out.exists(), "a page was written: {list}");
}

fn message(id: &str, index: &str) -> String {
    Catalog::french()
        .render(id, &[("index", index.to_owned())])
        .text
}

// OBS-T08 (section 3.1).
#[test]
fn a_faulty_list_is_refused_as_a_whole() {
    let root = workspace("t08");
    let data = repository();
    let first = intention(2, 3, "a1", 6, "navigation");
    let second = intention(2, 3, "a2", 6, "navigation");
    let refused = |faulty: Value, id: &str| {
        let list = text(&[first.clone(), faulty]);
        assert_refused(&root, &data, &list, &message(id, "2"));
    };

    // A field too many, then a field absent, at every level.
    let levels = ["", "/intent", "/intent/payload", "/intent/payload/claim"];
    for level in levels {
        let mut faulty = second.clone();
        let object = faulty
            .pointer_mut(level)
            .and_then(Value::as_object_mut)
            .expect("an object");
        let names: Vec<String> = object.keys().cloned().collect();
        object.insert("extra".to_owned(), json!(1));
        refused(faulty, "observer.error.intent_malformed");
        for name in names {
            let mut faulty = second.clone();
            faulty
                .pointer_mut(level)
                .and_then(Value::as_object_mut)
                .expect("an object")
                .remove(&name);
            refused(faulty, "observer.error.intent_malformed");
        }
    }
    refused(
        intention(1, 3, "a2", 6, "navigation"),
        "observer.error.intent_tick",
    );
    refused(
        intention(3, 3, "a1", 6, "navigation"),
        "observer.error.intent_repeated",
    );
    for (field, value) in [
        ("/intent/type", json!("logbook.entry.remove")),
        ("/intent/type_version", json!(2)),
    ] {
        let mut faulty = second.clone();
        *faulty.pointer_mut(field).expect("a field") = value;
        refused(faulty, "observer.error.intent_type");
    }
    assert_refused(
        &root,
        &data,
        "{}",
        &message("observer.error.intents_not_array", ""),
    );
    assert_refused(
        &root,
        &data,
        "[",
        &message("observer.error.intents_unreadable", ""),
    );

    // Equal ticks, and the same identifier from two characters, are admitted.
    let admitted = [first.clone(), intention(2, 4, "a1", 6, "navigation")];
    assert!(parse(&text(&admitted)).is_ok());
}

// OBS-T09 (section 3.2).
#[test]
fn an_empty_list_shows_the_initial_world_and_an_empty_timeline() {
    let catalog = Catalog::french();
    let html = page(&[], &catalog).html;
    assert_eq!(
        attributes(&html, "data-fact"),
        attributes(halves(&html).0, "data-fact")
    );
    assert_eq!(
        attributes(&html, "data-fact").len(),
        fact_ids(&reference_world()).len()
    );
    assert!(attributes(&html, "data-intent").is_empty());
    assert!(html.contains(&sentence(&catalog, "observer.timeline.empty")));
}

// Section 6: invalid world, unreadable list, unwritable page.
#[test]
fn an_unusable_input_or_output_gives_a_message_and_no_page() {
    let catalog = Catalog::french();
    let root = workspace("limits");
    copy_data(&root);
    let intents = root.join("intents.json");
    std::fs::write(&intents, "[]").expect("the list");

    let occupied = root.join("directory");
    std::fs::create_dir(&occupied).expect("a directory");
    let output = command(&root, &intents, &occupied);
    assert!(!output.status.success());
    let expected = catalog.render(
        "observer.error.page_unwritable",
        &[("path", occupied.display().to_string())],
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim_end(),
        expected.text
    );

    let out = root.join("page.html");
    let output = command(&root, &root.join("absent.json"), &out);
    assert!(!output.status.success());
    assert!(!out.exists());

    std::fs::write(root.join("data/monde-reference/lieu.json"), "{").expect("a damaged world");
    let output = command(&root, &intents, &out);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("world.not_json"));
    assert!(!out.exists());
}

// WD-T10 (specs/noyau/stockage-du-monde-postgresql.md, section 3.3): the two origins exclude
// each other, and an unreadable database never falls back to the files.
#[test]
fn the_database_is_the_default_origin_and_has_no_fallback() {
    let catalog = Catalog::french();
    let root = workspace("origin");
    copy_data(&root);
    let intents = root.join("intents.json");
    std::fs::write(&intents, "[]").expect("the list");
    let out = root.join("page.html");
    let absent = root.join("absent.json");
    let absent = absent.to_str().expect("a path");

    let both = ["--from-files", "--pg-config", absent];
    assert!(!command_with(&root, &intents, &out, &both).status.success());

    let output = command_with(&root, &intents, &out, &["--pg-config", absent]);
    assert!(!output.status.success());
    let expected = catalog.render(
        "observer.error.database",
        &[
            ("cause", "pg_config_unreadable".to_owned()),
            ("location", absent.to_owned()),
        ],
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim_end(),
        expected.text.trim_end()
    );
    assert!(!out.exists());
}
