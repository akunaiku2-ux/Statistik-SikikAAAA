//! Safe parser for a deliberately small, explicit cross-software script subset.
//!
//! This module translates supported Stata, SPSS, and EViews commands into a
//! method-oriented intermediate representation. It never evaluates source
//! text, invokes a shell, or silently ignores an unsupported command.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptLanguage {
    Stata,
    Spss,
    Eviews,
}

impl ScriptLanguage {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "stata" => Some(Self::Stata),
            "spss" => Some(Self::Spss),
            "eviews" => Some(Self::Eviews),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stata => "stata",
            Self::Spss => "spss",
            Self::Eviews => "eviews",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptOption {
    Boolean(bool),
    Integer(i64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptCommand {
    pub method_id: String,
    pub roles: BTreeMap<String, Vec<String>>,
    pub options: BTreeMap<String, ScriptOption>,
    pub source_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptPlan {
    pub language: ScriptLanguage,
    pub commands: Vec<ScriptCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptError {
    UnsupportedLanguage(String),
    UnsupportedCommand { line: usize, command: String },
    InvalidSyntax { line: usize, detail: String },
    EmptyProgram,
}

impl Display for ScriptError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedLanguage(language) => {
                write!(f, "script language is not supported: {language}")
            }
            Self::UnsupportedCommand { line, command } => {
                write!(f, "unsupported script command on line {line}: {command}")
            }
            Self::InvalidSyntax { line, detail } => {
                write!(f, "invalid script syntax on line {line}: {detail}")
            }
            Self::EmptyProgram => f.write_str("script contains no supported commands"),
        }
    }
}

impl Error for ScriptError {}

/// Parses the supported script subset into an intermediate plan.
pub fn parse_script(language: &str, source: &str) -> Result<ScriptPlan, ScriptError> {
    let language = ScriptLanguage::parse(language)
        .ok_or_else(|| ScriptError::UnsupportedLanguage(language.to_owned()))?;
    let statements = match language {
        ScriptLanguage::Spss => split_spss_statements(source)?,
        ScriptLanguage::Stata | ScriptLanguage::Eviews => split_line_statements(source),
    };

    let mut commands = Vec::new();
    commands
        .try_reserve_exact(statements.len())
        .map_err(|_| ScriptError::InvalidSyntax {
            line: 1,
            detail: "unable to allocate script plan".to_owned(),
        })?;
    for (line, statement) in statements {
        let normalized = statement.trim();
        if normalized.is_empty() || is_comment(language, normalized) {
            continue;
        }
        let command = match language {
            ScriptLanguage::Stata => parse_stata_command(normalized, line)?,
            ScriptLanguage::Spss => parse_spss_command(normalized, line)?,
            ScriptLanguage::Eviews => parse_eviews_command(normalized, line)?,
        };
        commands.push(command);
    }
    if commands.is_empty() {
        return Err(ScriptError::EmptyProgram);
    }
    Ok(ScriptPlan { language, commands })
}

fn split_line_statements(source: &str) -> Vec<(usize, String)> {
    source
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, strip_line_comment(line).trim().to_owned()))
        .collect()
}

fn split_spss_statements(source: &str) -> Result<Vec<(usize, String)>, ScriptError> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut line = 1usize;
    let mut start_line = 1usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = source.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\n' {
            line += 1;
        }
        if character == '\'' && !in_double {
            in_single = !in_single;
        } else if character == '"' && !in_single {
            in_double = !in_double;
        }
        if character == '.' && !in_single && !in_double {
            if !current.trim().is_empty() {
                statements.push((start_line, current.trim().to_owned()));
            }
            current.clear();
            start_line = line;
        } else {
            current.push(character);
        }
        if character == '\\' && (in_single || in_double) {
            if let Some(escaped) = chars.next() {
                current.push(escaped);
                if escaped == '\n' {
                    line += 1;
                }
            }
        }
    }
    if in_single || in_double {
        return Err(ScriptError::InvalidSyntax {
            line: start_line,
            detail: "unterminated quoted string".to_owned(),
        });
    }
    if !current.trim().is_empty() {
        statements.push((start_line, current.trim().to_owned()));
    }
    Ok(statements)
}

fn strip_line_comment(line: &str) -> &str {
    let trimmed = line.trim_start();
    if trimmed.starts_with('*') || trimmed.starts_with("//") || trimmed.starts_with('\'') {
        return "";
    }
    let mut in_single = false;
    let mut in_double = false;
    let bytes = line.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'/' if !in_single && !in_double && bytes.get(index + 1) == Some(&b'/') => {
                return &line[..index];
            }
            _ => {}
        }
        index += 1;
    }
    line
}

fn is_comment(language: ScriptLanguage, statement: &str) -> bool {
    let trimmed = statement.trim_start();
    match language {
        ScriptLanguage::Stata => trimmed.starts_with('*') || trimmed.starts_with("//"),
        ScriptLanguage::Spss => {
            let upper = trimmed.to_ascii_uppercase();
            trimmed.starts_with('*') || upper.starts_with("COMMENT ")
        }
        ScriptLanguage::Eviews => trimmed.starts_with('\'') || trimmed.starts_with("//"),
    }
}

fn parse_stata_command(statement: &str, line: usize) -> Result<ScriptCommand, ScriptError> {
    let tokens = words(statement);
    if statement.contains(',')
        || tokens
            .iter()
            .any(|token| token.eq_ignore_ascii_case("if") || token.eq_ignore_ascii_case("in"))
    {
        return Err(invalid(
            line,
            "Stata options and if/in qualifiers are outside the supported subset",
        ));
    }
    let command = tokens.first().map(|word| word.to_ascii_lowercase());
    match command.as_deref() {
        Some("summarize") | Some("summarise") | Some("summ") => {
            let variables = checked_variables(&tokens[1..], line)?;
            Ok(run_command(
                "general.descriptives.summary",
                "variables",
                variables,
                line,
            ))
        }
        Some("regress") | Some("reg") => {
            if tokens.len() < 3 {
                return Err(invalid(
                    line,
                    "regress requires a dependent variable and predictor",
                ));
            }
            let dependent = checked_variable(&tokens[1], line)?;
            let predictors = checked_variables(&tokens[2..], line)?;
            let mut roles = BTreeMap::new();
            roles.insert("dependent".to_owned(), vec![dependent]);
            roles.insert("predictors".to_owned(), predictors);
            Ok(ScriptCommand {
                method_id: "general.reg.ols".to_owned(),
                roles,
                options: BTreeMap::new(),
                source_line: line,
            })
        }
        _ => Err(unsupported(line, statement)),
    }
}

fn parse_spss_command(statement: &str, line: usize) -> Result<ScriptCommand, ScriptError> {
    let command = first_word(statement);
    if command.eq_ignore_ascii_case("DESCRIPTIVES") {
        let tail = statement[command.len()..].trim();
        if tail.contains('/') {
            return Err(invalid(
                line,
                "DESCRIPTIVES subcommands and options are outside the supported subset",
            ));
        }
        if !spss_clause_keyword(tail).eq_ignore_ascii_case("VARIABLES") {
            return Err(invalid(
                line,
                "DESCRIPTIVES requires one VARIABLES clause",
            ));
        }
        let variables = parse_spss_variable_list(tail, "VARIABLES", line)?;
        return Ok(run_command(
            "general.descriptives.summary",
            "variables",
            variables,
            line,
        ));
    }
    if command.eq_ignore_ascii_case("REGRESSION") {
        let clauses = statement
            .split('/')
            .map(str::trim)
            .filter(|clause| !clause.is_empty())
            .collect::<Vec<_>>();
        if clauses.len() != 3
            || !clauses[0].eq_ignore_ascii_case("REGRESSION")
            || !spss_clause_keyword(clauses[1]).eq_ignore_ascii_case("DEPENDENT")
            || !spss_clause_keyword(clauses[2]).eq_ignore_ascii_case("METHOD")
        {
            return Err(invalid(
                line,
                "REGRESSION supports only one DEPENDENT clause and METHOD=ENTER",
            ));
        }
        let dependent = parse_spss_variable_list(clauses[1], "DEPENDENT", line)?;
        if dependent.len() != 1 {
            return Err(invalid(
                line,
                "REGRESSION requires exactly one DEPENDENT variable",
            ));
        }
        let predictors = parse_spss_variable_list(clauses[2], "METHOD", line)?;
        let mut roles = BTreeMap::new();
        roles.insert("dependent".to_owned(), dependent);
        roles.insert("predictors".to_owned(), predictors);
        return Ok(ScriptCommand {
            method_id: "general.reg.ols".to_owned(),
            roles,
            options: BTreeMap::from([(
                "include_intercept".to_owned(),
                ScriptOption::Boolean(true),
            )]),
            source_line: line,
        });
    }
    Err(unsupported(line, statement))
}

fn first_word(statement: &str) -> &str {
    statement.split_whitespace().next().unwrap_or_default()
}

fn spss_clause_keyword(clause: &str) -> &str {
    clause
        .split(|character: char| character.is_whitespace() || character == '=')
        .find(|token| !token.is_empty())
        .unwrap_or_default()
}

fn parse_spss_variable_list(
    statement: &str,
    marker: &str,
    line: usize,
) -> Result<Vec<String>, ScriptError> {
    let upper = statement.to_ascii_uppercase();
    let marker_upper = marker.to_ascii_uppercase();
    let start = upper
        .find(&marker_upper)
        .ok_or_else(|| invalid(line, &format!("missing {marker} clause")))?;
    let after = &statement[start + marker.len()..];
    let after = after.trim_start();
    let after = after.strip_prefix('=').unwrap_or(after);
    let after = after.trim_start();
    let end = after.find('/').unwrap_or(after.len());
    let list = after[..end]
        .trim()
        .trim_start_matches("= ")
        .trim_end_matches('.')
        .trim();
    let tokens = words(list);
    if marker.eq_ignore_ascii_case("METHOD") {
        if tokens.is_empty() {
            return Err(invalid(
                line,
                "METHOD clause must name ENTER and at least one predictor",
            ));
        }
        if !tokens[0].eq_ignore_ascii_case("ENTER") {
            return Err(invalid(
                line,
                "only REGRESSION METHOD=ENTER is supported",
            ));
        }
        let mut predictors = Vec::new();
        for token in tokens.iter().skip(1) {
            predictors.push(checked_variable(token, line)?);
        }
        if predictors.is_empty() {
            return Err(invalid(
                line,
                "METHOD=ENTER requires at least one predictor",
            ));
        }
        return Ok(predictors);
    }
    checked_variables(&tokens, line)
}

fn parse_eviews_command(statement: &str, line: usize) -> Result<ScriptCommand, ScriptError> {
    let tokens = words(statement);
    let equation_index = if tokens
        .first()
        .is_some_and(|token| token.eq_ignore_ascii_case("equation"))
    {
        1
    } else {
        0
    };
    if tokens
        .get(equation_index)
        .is_some_and(|equation| equation.to_ascii_lowercase().ends_with(".ls"))
    {
        let dependent_index = equation_index + 1;
        if tokens.len() <= dependent_index + 1 {
            return Err(invalid(
                line,
                "equation.ls requires a dependent variable and predictor",
            ));
        }
        let dependent = checked_variable(&tokens[dependent_index], line)?;
        let mut include_intercept = false;
        let mut predictors = Vec::new();
        for token in &tokens[dependent_index + 1..] {
            if token.eq_ignore_ascii_case("c") {
                if include_intercept {
                    return Err(invalid(
                        line,
                        "equation.ls accepts at most one constant term",
                    ));
                }
                include_intercept = true;
            } else {
                predictors.push(checked_variable(token, line)?);
            }
        }
        if predictors.is_empty() {
            return Err(invalid(
                line,
                "equation.ls requires at least one predictor",
            ));
        }
        let mut roles = BTreeMap::new();
        roles.insert("dependent".to_owned(), vec![dependent]);
        roles.insert("predictors".to_owned(), predictors);
        return Ok(ScriptCommand {
            method_id: "general.reg.ols".to_owned(),
            roles,
            options: BTreeMap::from([(
                "include_intercept".to_owned(),
                ScriptOption::Boolean(include_intercept),
            )]),
            source_line: line,
        });
    }
    if tokens.first().is_some_and(|token| token.eq_ignore_ascii_case("show")) {
        if tokens.len() != 2 || !tokens[1].to_ascii_lowercase().ends_with(".stats") {
            return Err(invalid(
                line,
                "show supports exactly one variable.stats target",
            ));
        }
        let variable_end = tokens[1]
            .len()
            .checked_sub(".stats".len())
            .ok_or_else(|| invalid(line, "show target must end in .stats"))?;
        let variable = tokens[1]
            .get(..variable_end)
            .ok_or_else(|| invalid(line, "show target must end in .stats"))?;
        return Ok(run_command(
            "general.descriptives.summary",
            "variables",
            vec![checked_variable(variable, line)?],
            line,
        ));
    }
    Err(unsupported(line, statement))
}

fn run_command(
    method_id: &str,
    role: &str,
    variables: Vec<String>,
    source_line: usize,
) -> ScriptCommand {
    ScriptCommand {
        method_id: method_id.to_owned(),
        roles: BTreeMap::from([(role.to_owned(), variables)]),
        options: BTreeMap::new(),
        source_line,
    }
}

fn checked_variables(values: &[String], line: usize) -> Result<Vec<String>, ScriptError> {
    if values.is_empty() {
        return Err(invalid(line, "at least one variable is required"));
    }
    values
        .iter()
        .map(|value| checked_variable(value, line))
        .collect()
}

fn checked_variable(value: &str, line: usize) -> Result<String, ScriptError> {
    let valid = value
        .chars()
        .enumerate()
        .all(|(index, character)| {
            if index == 0 {
                character == '_' || character.is_ascii_alphabetic()
            } else {
                character == '_' || character.is_ascii_alphanumeric()
            }
        });
    if value.is_empty() || !valid {
        return Err(invalid(
            line,
            "variable names must use ASCII letters, digits, and underscores",
        ));
    }
    Ok(value.to_owned())
}

fn words(statement: &str) -> Vec<String> {
    statement
        .split_whitespace()
        .map(|token| token.trim_matches(|character: char| character == '.' || character == ',' || character == ';').to_owned())
        .filter(|token| !token.is_empty())
        .collect()
}

fn unsupported(line: usize, statement: &str) -> ScriptError {
    let command = statement.chars().take(96).collect::<String>();
    ScriptError::UnsupportedCommand { line, command }
}

fn invalid(line: usize, detail: &str) -> ScriptError {
    ScriptError::InvalidSyntax {
        line,
        detail: detail.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_script, ScriptError};

    #[test]
    fn stata_summary_and_regression_compile_to_method_calls() {
        let plan = parse_script("stata", "* comment\nsummarize x y\nregress y x z").unwrap();
        assert_eq!(plan.commands.len(), 2);
        assert_eq!(plan.commands[0].method_id, "general.descriptives.summary");
        assert_eq!(plan.commands[0].roles["variables"], vec!["x", "y"]);
        assert_eq!(plan.commands[1].method_id, "general.reg.ols");
        assert_eq!(plan.commands[1].roles["dependent"], vec!["y"]);
        assert_eq!(plan.commands[1].roles["predictors"], vec!["x", "z"]);
    }

    #[test]
    fn spss_descriptives_and_regression_parse_case_insensitively() {
        let plan = parse_script(
            "spss",
            "DESCRIPTIVES VARIABLES = score age.\nREGRESSION /DEPENDENT score /METHOD=ENTER age.",
        )
        .unwrap();
        assert_eq!(plan.commands.len(), 2);
        assert_eq!(plan.commands[0].roles["variables"], vec!["score", "age"]);
        assert_eq!(plan.commands[1].roles["dependent"], vec!["score"]);
        assert_eq!(plan.commands[1].roles["predictors"], vec!["age"]);
    }

    #[test]
    fn eviews_least_squares_and_stats_parse_with_explicit_intercept() {
        let plan = parse_script("eviews", "equation eq1.ls y c x1 x2\nshow y.stats").unwrap();
        assert_eq!(plan.commands.len(), 2);
        assert_eq!(plan.commands[0].roles["predictors"], vec!["x1", "x2"]);
        assert_eq!(plan.commands[0].options["include_intercept"], super::ScriptOption::Boolean(true));
        assert_eq!(plan.commands[1].roles["variables"], vec!["y"]);

        let no_constant = parse_script("eviews", "eq2.ls y x1").unwrap();
        assert_eq!(no_constant.commands[0].roles["predictors"], vec!["x1"]);
        assert_eq!(
            no_constant.commands[0].options["include_intercept"],
            super::ScriptOption::Boolean(false)
        );
    }

    #[test]
    fn unsupported_options_and_qualifiers_are_not_silently_ignored() {
        assert!(matches!(
            parse_script("spss", "REGRESSION /DEPENDENT y /METHOD=BACKWARD x"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
        assert!(matches!(
            parse_script("spss", "DESCRIPTIVES VARIABLES=x /STATISTICS=MEAN"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
        assert!(matches!(
            parse_script("spss", "DESCRIPTIVES EXTRA VARIABLES=x"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
        assert!(matches!(
            parse_script("spss", "REGRESSION EXTRA /DEPENDENT y /METHOD=ENTER x"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
        assert!(matches!(
            parse_script("stata", "summarize x, detail"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
        assert!(matches!(
            parse_script("eviews", "show x.stats y.stats"),
            Err(ScriptError::InvalidSyntax { .. })
        ));
    }

    #[test]
    fn unsupported_commands_and_languages_fail_loudly() {
        assert!(matches!(
            parse_script("stata", "do dangerous.do"),
            Err(ScriptError::UnsupportedCommand { .. })
        ));
        assert!(matches!(
            parse_script("python", "print(1)"),
            Err(ScriptError::UnsupportedLanguage(_))
        ));
    }
}
