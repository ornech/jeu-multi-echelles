//! From the text of a rule file to a `RuleDefinition` (specification, sections 2, 5 and 6).

use std::collections::{BTreeMap, BTreeSet};

use kernel::{
    Condition, Emission, Expr, ExprError, Incomplete, Parameter, RuleDefinition, RuleType,
    SeriesDeclaration, Source, Step, TypeRef, is_name, parse_expr,
};
use toml::{Table, Value};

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
    TriggerNotConsumed,
    WriteWithoutFact,
    FictiveForm,
    InvalidJson,
    SeriesNotConsumed,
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
            Self::TriggerNotConsumed => "declencheur_non_lu",
            Self::WriteWithoutFact => "ecriture_sans_fait",
            Self::FictiveForm => "forme_fictive_hors_exception",
            Self::InvalidJson => "json_invalide",
            Self::SeriesNotConsumed => "serie_type_non_lu",
        }
    }
}

/// Refusal of a file: the cause and, when there is one, the name at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub cause: LoadCause,
    pub subject: Option<String>,
    /// The parameter at fault, when the refusal concerns one.
    pub parameter: Option<String>,
}

impl LoadError {
    pub(crate) fn new(cause: LoadCause) -> Self {
        Self {
            cause,
            subject: None,
            parameter: None,
        }
    }

    pub(crate) fn about(cause: LoadCause, subject: &str) -> Self {
        Self {
            cause,
            subject: Some(subject.to_owned()),
            parameter: None,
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
    let consumes = file
        .texts("consumes")?
        .iter()
        .map(|text| type_ref(text, "consumes"))
        .collect::<Result<Vec<_>, _>>()?;
    let trigger = type_ref(&file.text("trigger")?, "trigger")?;
    let source = source(file.table("source")?)?;
    let parameters = file
        .tables("parameters")?
        .into_iter()
        .map(parameter)
        .collect::<Result<Vec<_>, _>>()?;
    let series = file
        .tables("series")?
        .into_iter()
        .map(series_declaration)
        .collect::<Result<Vec<_>, _>>()?;
    let raw_steps = file
        .tables("steps")?
        .into_iter()
        .map(raw_step)
        .collect::<Result<Vec<_>, _>>()?;
    if raw_steps.is_empty() {
        return Err(LoadError::about(LoadCause::MissingField, "steps"));
    }
    let emissions = file
        .required_tables("emissions")?
        .into_iter()
        .map(emission)
        .collect::<Result<Vec<_>, _>>()?;
    if emissions.is_empty() {
        return Err(LoadError::about(LoadCause::InvalidField, "emissions"));
    }
    file.finish()?;

    check_series(&series, &parameters, &consumes)?;
    let steps = steps(&reads, &parameters, &series, raw_steps)?;
    if !consumes.contains(&trigger) {
        return Err(LoadError::about(
            LoadCause::TriggerNotConsumed,
            &trigger.name,
        ));
    }
    check_outputs(&reads, &writes, &steps, &emissions)?;
    Ok(RuleDefinition {
        key,
        version,
        entry_tick,
        rule_type,
        reads,
        writes,
        consumes,
        trigger,
        source,
        parameters,
        steps,
        emissions,
        series,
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

/// A fact type with its version, such as `duty.assessed@1`.
fn type_ref(text: &str, field: &str) -> Result<TypeRef, LoadError> {
    text.split_once('@')
        .filter(|(name, _)| !name.is_empty())
        .and_then(|(name, version)| {
            Some(TypeRef {
                name: name.to_owned(),
                version: version.parse().ok()?,
            })
        })
        .ok_or_else(|| LoadError::about(LoadCause::InvalidField, field))
}

/// The form of a rule is never a fictive choice: a fictive form is admitted only as a
/// documented exception, which has its own status.
const FICTIVE_STATUS: &str = "CHOIX FICTIF";

fn source(mut fields: Fields) -> Result<Source, LoadError> {
    let source = Source {
        key: fields.text("key")?,
        page: fields.optional_text("page")?,
        status: fields.text("status")?,
    };
    fields.finish()?;
    if source.status == FICTIVE_STATUS {
        return Err(LoadError::about(LoadCause::FictiveForm, "source"));
    }
    Ok(source)
}

fn parameter(mut fields: Fields) -> Result<Parameter, LoadError> {
    let name = fields.name("name")?;
    parameter_body(name.clone(), fields).map_err(|error| LoadError {
        parameter: Some(name),
        ..error
    })
}

fn parameter_body(name: String, mut fields: Fields) -> Result<Parameter, LoadError> {
    let parameter = Parameter {
        name,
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

fn emission(mut fields: Fields) -> Result<Emission, LoadError> {
    let fact = type_ref(&fields.text("fact")?, "fact")?;
    let values = fields.text_map("fields")?;
    let when = fields.optional_text("when")?;
    let unless = fields.optional_text("unless")?;
    fields.finish()?;
    let condition = match (when, unless) {
        (None, None) => None,
        (Some(name), None) => Some(Condition::When(name)),
        (None, Some(name)) => Some(Condition::Unless(name)),
        (Some(_), Some(_)) => return Err(LoadError::about(LoadCause::InvalidField, "unless")),
    };
    Ok(Emission {
        fact,
        fields: values,
        condition,
    })
}

/// A series of the rule (specs/noyau/series-des-regles.md, section 3.1).
fn series_declaration(mut fields: Fields) -> Result<SeriesDeclaration, LoadError> {
    let declaration = SeriesDeclaration {
        name: fields.name("name")?,
        fact: type_ref(&fields.text("fact")?, "fact")?,
        keys: fields.texts("keys")?,
        value: fields.text("value")?,
        weight: fields.optional_text("weight")?,
        period: fields.text("period")?,
        window: fields.text("window")?,
        incomplete: incomplete(&fields.text("incomplete")?)?,
    };
    fields.finish()?;
    if declaration.keys.is_empty() {
        return Err(LoadError::about(LoadCause::InvalidField, "keys"));
    }
    Ok(declaration)
}

fn incomplete(text: &str) -> Result<Incomplete, LoadError> {
    match text {
        "wait" => Ok(Incomplete::Wait),
        "partial" => Ok(Incomplete::Partial),
        _ => Err(LoadError::about(LoadCause::InvalidField, "incomplete")),
    }
}

/// A series reads a consumed type, over a period and a window that are parameters.
fn check_series(
    series: &[SeriesDeclaration],
    parameters: &[Parameter],
    consumes: &[TypeRef],
) -> Result<(), LoadError> {
    for declaration in series {
        if !consumes.contains(&declaration.fact) {
            return Err(LoadError::about(
                LoadCause::SeriesNotConsumed,
                &declaration.fact.name,
            ));
        }
        for name in [&declaration.period, &declaration.window] {
            if !parameters.iter().any(|parameter| &parameter.name == name) {
                return Err(LoadError::about(LoadCause::UndeclaredName, name));
            }
        }
    }
    Ok(())
}

/// Parses the expressions in file order: each one reads properties, parameters, series and
/// earlier steps.
fn steps(
    reads: &[String],
    parameters: &[Parameter],
    series: &[SeriesDeclaration],
    raw_steps: Vec<(String, String)>,
) -> Result<Vec<Step>, LoadError> {
    let series_tables: Vec<String> = series
        .iter()
        .flat_map(|declaration| [declaration.amount_name(), declaration.quantity_name()])
        .collect();
    let mut properties: BTreeSet<&str> = reads.iter().map(String::as_str).collect();
    let mut declared = properties.clone();
    for parameter in parameters {
        if !declared.insert(&parameter.name) {
            return Err(LoadError::about(LoadCause::DuplicateName, &parameter.name));
        }
    }
    let mut known: BTreeSet<String> = declared.into_iter().map(str::to_owned).collect();
    for declaration in series {
        for name in [
            declaration.amount_name(),
            declaration.quantity_name(),
            declaration.periods_name(),
        ] {
            if !known.insert(name.clone()) {
                return Err(LoadError::about(LoadCause::DuplicateName, &name));
            }
        }
    }
    properties.extend(series_tables.iter().map(String::as_str));
    let mut steps = Vec::with_capacity(raw_steps.len());
    for (name, text) in raw_steps {
        let expr = parse_expr(&text).map_err(expression_refusal)?;
        check_names(&expr, &known, &properties)?;
        if !known.insert(name.clone()) {
            return Err(LoadError::about(LoadCause::DuplicateName, &name));
        }
        steps.push(Step { name, expr });
    }
    Ok(steps)
}

fn expression_refusal(error: ExprError) -> LoadError {
    match error {
        ExprError::NumericLiteral => LoadError::new(LoadCause::NumericLiteral),
        ExprError::Invalid => LoadError::new(LoadCause::InvalidExpression),
        ExprError::UnknownOperation(name) => LoadError::about(LoadCause::UnknownOperation, &name),
    }
}

fn check_names(
    expr: &Expr,
    known: &BTreeSet<String>,
    properties: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    match expr {
        Expr::Name(name) if known.contains(name) => Ok(()),
        Expr::Name(name) => Err(LoadError::about(LoadCause::UndeclaredName, name)),
        Expr::Add(a, b)
        | Expr::Sub(a, b)
        | Expr::Mul(a, b)
        | Expr::FloorDiv(a, b)
        | Expr::Max(a, b) => {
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

/// Emissions cite steps or simple read properties; every written name is a step that they cite.
fn check_outputs(
    reads: &[String],
    writes: &[String],
    steps: &[Step],
    emissions: &[Emission],
) -> Result<(), LoadError> {
    let mut tables = BTreeSet::new();
    for step in steps {
        collect_tables(&step.expr, &mut tables);
    }
    let is_step = |name: &String| steps.iter().any(|step| &step.name == name);
    let is_value =
        |name: &String| is_step(name) || (reads.contains(name) && !tables.contains(name.as_str()));
    let cited: Vec<&String> = emissions
        .iter()
        .flat_map(|emission| {
            let condition = emission
                .condition
                .as_ref()
                .map(|condition| match condition {
                    Condition::When(name) | Condition::Unless(name) => name,
                });
            emission.fields.values().chain(condition)
        })
        .collect();
    if let Some(name) = cited.iter().find(|name| !is_value(name)) {
        return Err(LoadError::about(LoadCause::UnknownOutput, name));
    }
    if let Some(name) = writes
        .iter()
        .find(|name| !is_step(name) || !cited.contains(name))
    {
        return Err(LoadError::about(LoadCause::WriteWithoutFact, name));
    }
    Ok(())
}

/// Names used as the table of a lookup.
fn collect_tables<'a>(expr: &'a Expr, tables: &mut BTreeSet<&'a str>) {
    match expr {
        Expr::Name(_) => {}
        Expr::Add(a, b)
        | Expr::Sub(a, b)
        | Expr::Mul(a, b)
        | Expr::FloorDiv(a, b)
        | Expr::Max(a, b) => {
            collect_tables(a, tables);
            collect_tables(b, tables);
        }
        Expr::Lookup { table, keys } => {
            tables.insert(table);
            for key in keys {
                collect_tables(key, tables);
            }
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
        if is_name(&text) {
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
        self.required_tables(field)
    }

    fn required_tables(&mut self, field: &str) -> Result<Vec<Fields>, LoadError> {
        self.array(field)?
            .into_iter()
            .map(|item| as_table(item, field))
            .collect()
    }

    /// An optional table whose values are texts; absent means empty.
    fn text_map(&mut self, field: &str) -> Result<BTreeMap<String, String>, LoadError> {
        let Some(value) = self.0.remove(field) else {
            return Ok(BTreeMap::new());
        };
        as_table(value, field)?
            .0
            .into_iter()
            .map(|(key, value)| Ok((key, as_text(value, field)?)))
            .collect()
    }

    fn texts(&mut self, field: &str) -> Result<Vec<String>, LoadError> {
        self.array(field)?
            .into_iter()
            .map(|item| as_text(item, field))
            .collect()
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
