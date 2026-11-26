//! From the text of a rule file to a `RuleDefinition` (specification, sections 2, 5 and 6).

use std::collections::BTreeSet;

use toml::{Table, Value};

use crate::expr::{self, Expr};

/// Content of the `rule.defined` fact. Lists keep the order of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDefinition {
    pub key: String,
    pub version: u64,
    pub entry_tick: u64,
    pub rule_type: RuleType,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub emits: Vec<String>,
    pub consumes: Vec<String>,
    pub source: Source,
    pub parameters: Vec<Parameter>,
    pub steps: Vec<Step>,
    pub outputs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleType {
    Dynamic,
    Consequence,
    Information,
    ActorDecision,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub key: String,
    pub page: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub value: i64,
    pub unit: String,
    pub status: String,
    pub provisional: bool,
    pub replaced_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    pub expr: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadCause {
    InvalidToml,
    MissingField,
    UnknownField,
    InvalidField,
    Float,
    NumericLiteral,
    UndeclaredName,
    DuplicateName,
    UnknownOperation,
    InvalidExpression,
    ProvisionalWithoutReplacement,
    UnknownOutput,
}

impl LoadCause {
    /// Error code of the specification, section 5.
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidToml => "toml_invalide",
            Self::MissingField => "champ_manquant",
            Self::UnknownField => "champ_inconnu",
            Self::InvalidField => "champ_invalide",
            Self::Float => "flottant",
            Self::NumericLiteral => "litteral_numerique",
            Self::UndeclaredName => "nom_non_declare",
            Self::DuplicateName => "nom_en_double",
            Self::UnknownOperation => "operation_inconnue",
            Self::InvalidExpression => "expression_invalide",
            Self::ProvisionalWithoutReplacement => "provisoire_sans_remplacement",
            Self::UnknownOutput => "sortie_inconnue",
        }
    }
}

/// Refusal of a file: the cause and, when there is one, the name at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub cause: LoadCause,
    pub subject: Option<String>,
}

impl LoadError {
    pub(crate) fn new(cause: LoadCause) -> Self {
        Self {
            cause,
            subject: None,
        }
    }

    pub(crate) fn about(cause: LoadCause, subject: &str) -> Self {
        Self {
            cause,
            subject: Some(subject.to_owned()),
        }
    }
}

/// Loads one rule file. Either the whole file passes every check, or nothing is produced.
pub fn load(text: &str) -> Result<RuleDefinition, LoadError> {
    let table: Table = text
        .parse()
        .map_err(|_| LoadError::new(LoadCause::InvalidToml))?;
    if table.values().any(contains_float) {
        return Err(LoadError::new(LoadCause::Float));
    }
    let mut file = Fields(table);
    let key = file.text("key")?;
    let version = file.unsigned("version")?;
    let entry_tick = file.unsigned("entry_tick")?;
    let rule_type = rule_type(&file.text("type")?)?;
    let reads = file.texts("reads")?;
    let writes = file.texts("writes")?;
    let emits = file.fact_types("emits")?;
    let consumes = file.fact_types("consumes")?;
    let source = source(file.table("source")?)?;
    let parameters = file
        .tables("parameters")?
        .into_iter()
        .map(parameter)
        .collect::<Result<Vec<_>, _>>()?;
    let raw_steps = file
        .tables("steps")?
        .into_iter()
        .map(raw_step)
        .collect::<Result<Vec<_>, _>>()?;
    if raw_steps.is_empty() {
        return Err(LoadError::about(LoadCause::MissingField, "steps"));
    }
    let outputs = file.texts("outputs")?;
    file.finish()?;

    let steps = steps(&reads, &parameters, raw_steps)?;
    if let Some(output) = outputs
        .iter()
        .find(|output| !steps.iter().any(|step| &step.name == *output))
    {
        return Err(LoadError::about(LoadCause::UnknownOutput, output));
    }
    Ok(RuleDefinition {
        key,
        version,
        entry_tick,
        rule_type,
        reads,
        writes,
        emits,
        consumes,
        source,
        parameters,
        steps,
        outputs,
    })
}

fn contains_float(value: &Value) -> bool {
    match value {
        Value::Float(_) => true,
        Value::Array(items) => items.iter().any(contains_float),
        Value::Table(table) => table.values().any(contains_float),
        _ => false,
    }
}

fn rule_type(text: &str) -> Result<RuleType, LoadError> {
    match text {
        "dynamic" => Ok(RuleType::Dynamic),
        "consequence" => Ok(RuleType::Consequence),
        "information" => Ok(RuleType::Information),
        "actor_decision" => Ok(RuleType::ActorDecision),
        _ => Err(LoadError::about(LoadCause::InvalidField, "type")),
    }
}

fn source(mut fields: Fields) -> Result<Source, LoadError> {
    let source = Source {
        key: fields.text("key")?,
        page: fields.optional_text("page")?,
        status: fields.text("status")?,
    };
    fields.finish()?;
    Ok(source)
}

fn parameter(mut fields: Fields) -> Result<Parameter, LoadError> {
    let parameter = Parameter {
        name: fields.name("name")?,
        value: fields.integer("value")?,
        unit: fields.text("unit")?,
        status: fields.text("status")?,
        provisional: fields.boolean("provisional")?,
        replaced_by: fields.optional_text("replaced_by")?,
    };
    fields.finish()?;
    let replaced = parameter
        .replaced_by
        .as_deref()
        .is_some_and(|text| !text.trim().is_empty());
    if parameter.provisional && !replaced {
        return Err(LoadError::about(
            LoadCause::ProvisionalWithoutReplacement,
            &parameter.name,
        ));
    }
    Ok(parameter)
}

fn raw_step(mut fields: Fields) -> Result<(String, String), LoadError> {
    let step = (fields.name("name")?, fields.text("expr")?);
    fields.finish()?;
    Ok(step)
}

/// Parses the expressions in file order: each one reads properties, parameters and earlier steps.
fn steps(
    reads: &[String],
    parameters: &[Parameter],
    raw_steps: Vec<(String, String)>,
) -> Result<Vec<Step>, LoadError> {
    let properties: BTreeSet<&str> = reads.iter().map(String::as_str).collect();
    let mut declared = properties.clone();
    for parameter in parameters {
        if !declared.insert(&parameter.name) {
            return Err(LoadError::about(LoadCause::DuplicateName, &parameter.name));
        }
    }
    let mut known: BTreeSet<String> = declared.into_iter().map(str::to_owned).collect();
    let mut steps = Vec::with_capacity(raw_steps.len());
    for (name, text) in raw_steps {
        let expr = expr::parse(&text)?;
        check_names(&expr, &known, &properties)?;
        if !known.insert(name.clone()) {
            return Err(LoadError::about(LoadCause::DuplicateName, &name));
        }
        steps.push(Step { name, expr });
    }
    Ok(steps)
}

fn check_names(
    expr: &Expr,
    known: &BTreeSet<String>,
    properties: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    match expr {
        Expr::Name(name) if known.contains(name) => Ok(()),
        Expr::Name(name) => Err(LoadError::about(LoadCause::UndeclaredName, name)),
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::FloorDiv(a, b) => {
            check_names(a, known, properties)?;
            check_names(b, known, properties)
        }
        Expr::Lookup { table, keys } => {
            // A table is a world property: neither a parameter nor a step.
            if !properties.contains(table.as_str()) {
                return Err(LoadError::about(LoadCause::UndeclaredName, table));
            }
            keys.iter()
                .try_for_each(|key| check_names(key, known, properties))
        }
    }
}

/// Fields of a TOML table not yet read: what remains at the end is unknown.
struct Fields(Table);

impl Fields {
    fn take(&mut self, field: &str) -> Result<Value, LoadError> {
        self.0
            .remove(field)
            .ok_or_else(|| LoadError::about(LoadCause::MissingField, field))
    }

    fn finish(self) -> Result<(), LoadError> {
        match self.0.keys().next() {
            None => Ok(()),
            Some(field) => Err(LoadError::about(LoadCause::UnknownField, field)),
        }
    }

    fn text(&mut self, field: &str) -> Result<String, LoadError> {
        as_text(self.take(field)?, field)
    }

    fn optional_text(&mut self, field: &str) -> Result<Option<String>, LoadError> {
        self.0
            .remove(field)
            .map(|value| as_text(value, field))
            .transpose()
    }

    fn name(&mut self, field: &str) -> Result<String, LoadError> {
        let text = self.text(field)?;
        if expr::is_name(&text) {
            Ok(text)
        } else {
            Err(LoadError::about(LoadCause::InvalidField, field))
        }
    }

    fn integer(&mut self, field: &str) -> Result<i64, LoadError> {
        self.take(field)?
            .as_integer()
            .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
    }

    fn unsigned(&mut self, field: &str) -> Result<u64, LoadError> {
        u64::try_from(self.integer(field)?)
            .map_err(|_| LoadError::about(LoadCause::InvalidField, field))
    }

    fn boolean(&mut self, field: &str) -> Result<bool, LoadError> {
        self.take(field)?
            .as_bool()
            .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
    }

    fn table(&mut self, field: &str) -> Result<Fields, LoadError> {
        as_table(self.take(field)?, field)
    }

    fn array(&mut self, field: &str) -> Result<Vec<Value>, LoadError> {
        match self.take(field)? {
            Value::Array(items) => Ok(items),
            _ => Err(LoadError::about(LoadCause::InvalidField, field)),
        }
    }

    /// An array of tables; absent means empty (a rule may have no parameter).
    fn tables(&mut self, field: &str) -> Result<Vec<Fields>, LoadError> {
        if !self.0.contains_key(field) {
            return Ok(Vec::new());
        }
        self.array(field)?
            .into_iter()
            .map(|item| as_table(item, field))
            .collect()
    }

    fn texts(&mut self, field: &str) -> Result<Vec<String>, LoadError> {
        self.array(field)?
            .into_iter()
            .map(|item| as_text(item, field))
            .collect()
    }

    /// Fact types with their version, such as `duty.assessed@1`.
    fn fact_types(&mut self, field: &str) -> Result<Vec<String>, LoadError> {
        let types = self.texts(field)?;
        let versioned = |text: &String| {
            text.split_once('@')
                .is_some_and(|(name, version)| !name.is_empty() && version.parse::<u32>().is_ok())
        };
        if types.iter().all(versioned) {
            Ok(types)
        } else {
            Err(LoadError::about(LoadCause::InvalidField, field))
        }
    }
}

fn as_text(value: Value, field: &str) -> Result<String, LoadError> {
    match value {
        Value::String(text) => Ok(text),
        _ => Err(LoadError::about(LoadCause::InvalidField, field)),
    }
}

fn as_table(value: Value, field: &str) -> Result<Fields, LoadError> {
    match value {
        Value::Table(table) => Ok(Fields(table)),
        _ => Err(LoadError::about(LoadCause::InvalidField, field)),
    }
}
