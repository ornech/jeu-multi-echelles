//! PROVISIONAL(g1-storage): extraction of the M12 rule from the shared `.feature` for the acceptance
//! harness (plan section 6) ; exit: accepted decision on the durable FactLog schema.
//! The `.feature` is read, never written.

/// The rule alone, with the scenarios that can run, and the count of those that need PostgreSQL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub feature: String,
    /// Scenarios left out because they need PostgreSQL and no configuration file exists.
    pub excluded: usize,
    /// Every scenario of the rule.
    pub total: usize,
    /// Tags of the rule, without the `@`.
    pub tags: Vec<String>,
}

/// What the run really leaves out, and why. A zero is only ever `None`: it never hides an exclusion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exclusion {
    None,
    /// The tag filter drops the whole rule (it is tagged `@wip`, the default run is `not @wip`).
    TagFilter(usize),
    NoConfiguration(usize),
}

/// The exclusion of a run: the tag filter first (it drops every scenario of the rule), then the missing file.
pub fn exclusion(split: &Split, rule_selected: bool) -> Exclusion {
    if !rule_selected {
        return Exclusion::TagFilter(split.total);
    }
    if split.excluded > 0 {
        return Exclusion::NoConfiguration(split.excluded);
    }
    Exclusion::None
}

const LIBTEST_FLAGS: [&str; 3] = ["--ignored", "--include-ignored", "--nocapture"];

/// Drops the libtest options the cucumber parser rejects (`cargo test -- --ignored`, `--nocapture`,
/// `--test-threads N`): the harness has no libtest behind it, they have nothing to select.
pub fn without_libtest_options(args: Vec<String>) -> Vec<String> {
    let mut kept = Vec::new();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if LIBTEST_FLAGS.contains(&arg.as_str()) || arg.starts_with("--test-threads=") {
            continue;
        }
        if arg == "--test-threads" {
            iter.next();
            continue;
        }
        kept.push(arg);
    }
    kept
}

const RULE_MARK: &str = "(M12,";
const NO_DATABASE_STEP: &str = "le banc de stockage démarre";

/// The line `tools/ligne_m12.sh` copies into the verifier output.
pub fn excluded_line(exclusion: &Exclusion) -> String {
    match exclusion {
        Exclusion::None => "M12 non lancés : 0 scénario(s) (tous lancés)".to_string(),
        Exclusion::TagFilter(count) => {
            format!("M12 non lancés : {count} scénario(s) (écartés par le filtre d'étiquettes)")
        }
        Exclusion::NoConfiguration(count) => format!(
            "M12 non lancés : {count} scénario(s) (exige PostgreSQL ; fichier de configuration absent)"
        ),
    }
}

/// Keeps the M12 rule. Without a database, scenarios other than the two refusals are left out and counted.
pub fn split_rule(source: &str, with_database: bool) -> Result<Split, String> {
    let lines: Vec<&str> = source.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with("Règle:") && l.contains(RULE_MARK))
        .ok_or_else(|| format!("no rule marked {RULE_MARK} in the feature"))?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.trim_start().starts_with("Règle:"))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let tags: Vec<&str> = lines[..start]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with('@'))
        .copied()
        .collect();
    let mut out = String::from("# language: fr\nFonctionnalité: M12 stockage\n\n");
    let names: Vec<String> = tags
        .iter()
        .rev()
        .flat_map(|l| l.split_whitespace())
        .filter_map(|t| t.strip_prefix('@'))
        .map(str::to_string)
        .collect();
    for tag in tags.iter().rev() {
        out.push_str(tag);
        out.push('\n');
    }
    let body = &lines[start..end];
    let first_scenario = body
        .iter()
        .position(|l| l.trim_start().starts_with("Exemple:"))
        .unwrap_or(body.len());
    for line in &body[..first_scenario] {
        out.push_str(line);
        out.push('\n');
    }
    let mut scenarios: Vec<Vec<&str>> = Vec::new();
    for line in &body[first_scenario..] {
        if line.trim_start().starts_with("Exemple:") {
            scenarios.push(Vec::new());
        }
        scenarios.last_mut().expect("started").push(line);
    }
    let total = scenarios.len();
    let mut excluded = 0;
    for scenario in scenarios {
        let runs = with_database || scenario.iter().any(|l| l.contains(NO_DATABASE_STEP));
        if !runs {
            excluded += 1;
            continue;
        }
        for line in scenario {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(Split {
        feature: out,
        excluded,
        total,
        tags: names,
    })
}
