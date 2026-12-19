//! Independent fixture runner through the Rust JSON facade; never Android/JNI evidence.

use stat_data::{Column, ColumnData, Dataset};
use statforge::{new_session, parse_json_value, BridgeJsonValue as J, Job};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

type Res<T> = Result<T, Box<dyn Error>>;
const SUMMARY: &str = "general.descriptives.summary";
const EXPLORE: &str = "general.descriptives.explore";
const OLS: &str = "general.reg.ols";
const ANCOVA: &str = "general.anova.ancova";
const MANOVA: &str = "general.anova.manova";
const SUMMARY_KEYS: [&str; 11] = [
    "n",
    "missing",
    "mean",
    "sample_std_dev",
    "standard_error_mean",
    "min",
    "q1",
    "median",
    "q3",
    "max",
    "iqr",
];
const SUMMARY_EXTENDED_KEYS: [&str; 6] = [
    "skewness",
    "excess_kurtosis",
    "standard_error_skewness",
    "standard_error_excess_kurtosis",
    "mean_ci_95_lower",
    "mean_ci_95_upper",
];
const SUMMARY_REFERENCE_ID: &str = "joanes-gill-1998";
const EXPLORE_KEYS: [&str; 17] = [
    "n",
    "missing",
    "mean",
    "sample_std_dev",
    "standard_error_mean",
    "min",
    "q1",
    "median",
    "q3",
    "max",
    "iqr",
    "skewness",
    "kurtosis",
    "skewness_standard_error",
    "kurtosis_standard_error",
    "mean_ci95_low",
    "mean_ci95_high",
];
const OLS_KEYS: [&str; 6] = [
    "intercept",
    "slope",
    "residual_df",
    "r_squared",
    "intercept_se",
    "slope_se",
];

fn field<'a>(value: &'a J, key: &str) -> Res<&'a J> {
    value
        .get(key)
        .ok_or_else(|| format!("missing field {key}").into())
}
fn string<'a>(value: &'a J, key: &str) -> Res<&'a str> {
    field(value, key)?
        .as_str()
        .ok_or_else(|| format!("field {key} is not string").into())
}
fn number(value: &J) -> Res<f64> {
    value
        .as_f64()
        .ok_or_else(|| "missing or non-finite number".into())
}
fn array(value: &J) -> Res<&[J]> {
    value.as_array().ok_or_else(|| "expected array".into())
}
fn object(value: &J) -> Res<&BTreeMap<String, J>> {
    value.as_object().ok_or_else(|| "expected object".into())
}
fn obj(items: impl IntoIterator<Item = (String, J)>) -> J {
    J::Object(items.into_iter().collect())
}

fn await_job(job: &Job) -> Res<J> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let raw = job.poll();
        if raw.to_ascii_lowercase().contains("panicked at") {
            return Err("panic text in engine poll".into());
        }
        let poll = parse_json_value(&raw)?;
        match string(&poll, "state")? {
            "succeeded" | "failed" | "cancelled" => return Ok(poll),
            "queued" | "running" if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5))
            }
            "queued" | "running" => {
                let _ = job.cancel();
                return Err("job timeout".into());
            }
            _ => return Err("invalid job state".into()),
        }
    }
}

fn dataset(fixture: &J) -> Res<Dataset> {
    let columns = object(field(field(fixture, "dataset")?, "columns")?)?;
    if columns.is_empty() {
        return Err("dataset has no columns".into());
    }
    let mut built = Vec::new();
    let mut count = None;
    for (name, value) in columns {
        let values = array(value)?;
        if values.len() > 100_000 || count.is_some_and(|n| n != values.len()) {
            return Err("invalid fixture row count".into());
        }
        count = Some(values.len());
        let text = values.iter().any(|value| matches!(value, J::String(_)));
        let data = if text {
            let strings: Res<Vec<Option<String>>> = values
                .iter()
                .map(|v| match v {
                    J::Null => Ok(None),
                    J::String(value) => Ok(Some(value.clone())),
                    _ => Err("mixed string/numeric fixture column".into()),
                })
                .collect();
            ColumnData::Str(strings?)
        } else {
            let numbers: Res<Vec<Option<f64>>> = values
                .iter()
                .map(|v| {
                    if matches!(v, J::Null) {
                        Ok(None)
                    } else {
                        Ok(Some(number(v)?))
                    }
                })
                .collect();
            ColumnData::F64(numbers?)
        };
        built.push(Column::new(name, data)?);
    }
    Ok(Dataset::new(
        "fixture",
        "Oracle fixture",
        count.ok_or("no rows")?,
        built,
    )?)
}

fn request(fixture: &J, method: &str) -> Res<J> {
    let mut request = field(fixture, "request")?.clone();
    if string(&request, "method_id")? != method
        || string(&request, "dataset_id")? != "fixture"
        || string(&request, "profile")? != "neutral"
    {
        return Err("fixture request identity/profile mismatch".into());
    }
    if method == OLS {
        let roles = field(&request, "roles")?;
        let x = field(roles, "x")?.clone();
        let y = field(roles, "y")?.clone();
        if array(&x)?.len() != 1
            || array(&y)?.len() != 1
            || array(&x)?[0].as_str() != Some("x")
            || array(&y)?[0].as_str() != Some("y")
        {
            return Err("unsupported OLS role mapping".into());
        }
        let intercept = field(field(&request, "options")?, "intercept")?
            .as_bool()
            .ok_or("invalid intercept")?;
        if !intercept {
            return Err("OLS oracle requires intercept".into());
        }
        request.insert(
            "roles",
            obj([("dependent".into(), y), ("predictors".into(), x)]),
        );
        request.insert(
            "options",
            obj([("include_intercept".into(), J::Boolean(true))]),
        );
    } else if method == SUMMARY || method == EXPLORE {
        let variables = array(field(field(&request, "roles")?, "variables")?)?;
        if variables.len() != 1
            || variables[0].as_str() != Some("z")
            || !object(field(&request, "options")?)?.is_empty()
        {
            return Err("unsupported descriptive request".into());
        }
    }
    Ok(request)
}

fn table<'a>(result: &'a J, id: &str) -> Res<&'a J> {
    let mut matches = array(field(result, "blocks")?)?.iter().filter(|b| {
        b.get("type").and_then(J::as_str) == Some("table")
            && b.get("id").and_then(J::as_str) == Some(id)
    });
    let table = matches.next().ok_or("required table missing")?;
    if matches.next().is_some() {
        return Err("duplicate table id".into());
    }
    Ok(table)
}
fn table_rows(table: &J, index: &str) -> Res<BTreeMap<String, BTreeMap<String, J>>> {
    let mut keys = Vec::new();
    for column in array(field(table, "columns")?)? {
        keys.push(string(column, "key")?.to_owned());
    }
    if keys.iter().collect::<BTreeSet<_>>().len() != keys.len() {
        return Err("duplicate table column".into());
    }
    let position = keys
        .iter()
        .position(|key| key == index)
        .ok_or("missing table key column")?;
    let mut rows = BTreeMap::new();
    for row in array(field(table, "rows")?)? {
        let values = array(row)?;
        if values.len() != keys.len() {
            return Err("invalid table row width".into());
        }
        let name = values[position]
            .as_str()
            .ok_or("table row key is not string")?
            .to_owned();
        if rows
            .insert(
                name,
                keys.iter().cloned().zip(values.iter().cloned()).collect(),
            )
            .is_some()
        {
            return Err("duplicate table row key".into());
        }
    }
    Ok(rows)
}
fn extract_all_numeric_tables(result: &J) -> Res<BTreeMap<String, f64>> {
    let mut values: BTreeMap<String, f64> = BTreeMap::new();
    let mut duplicate_keys = BTreeSet::new();
    for block in array(field(result, "blocks")?)? {
        if block.get("type").and_then(J::as_str) != Some("table") {
            continue;
        }
        let columns = array(field(block, "columns")?)?;
        let keys: Vec<String> = columns
            .iter()
            .map(|column| string(column, "key").map(str::to_owned))
            .collect::<Res<_>>()?;
        for row in array(field(block, "rows")?)? {
            let cells = array(row)?;
            if cells.len() != keys.len() {
                return Err("invalid result table row width".into());
            }
            for (key, cell) in keys.iter().zip(cells) {
                if let Ok(value) = number(cell) {
                    if duplicate_keys.contains(key) {
                        continue;
                    }
                    if let Some(previous) = values.get(key) {
                        if (*previous - value).abs() > 1e-12 {
                            values.remove(key);
                            duplicate_keys.insert(key.clone());
                        }
                    } else {
                        values.insert(key.clone(), value);
                    }
                }
            }
        }
    }
    Ok(values)
}

fn extract(method: &str, poll: &J, extended_summary: bool) -> Res<BTreeMap<String, f64>> {
    if string(poll, "state")? != "succeeded" {
        let detail = poll.get("error").map(J::to_json).unwrap_or_default();
        return Err(format!("job did not succeed: {detail}").into());
    }
    let result = field(poll, "result")?;
    if string(result, "method_id")? != method {
        return Err("wrong result method id".into());
    }
    let mut values = BTreeMap::new();
    if method == SUMMARY || method == EXPLORE {
        let (table_id, keys, description) = if method == SUMMARY {
            let keys = if extended_summary {
                SUMMARY_KEYS
                    .iter()
                    .chain(SUMMARY_EXTENDED_KEYS.iter())
                    .copied()
                    .collect::<Vec<_>>()
            } else {
                SUMMARY_KEYS.to_vec()
            };
            ("descriptives.summary", keys, "summary")
        } else {
            ("descriptives.explore", EXPLORE_KEYS.to_vec(), "exploratory")
        };
        let rows = table_rows(table(result, table_id)?, "variable")?;
        if rows.len() != 1 {
            return Err(format!("expected exactly one {description} row").into());
        }
        let row = rows.get("z").ok_or("descriptive variable z missing")?;
        for &key in &keys {
            values.insert(
                key.to_owned(),
                number(row.get(key).ok_or("descriptive value missing")?)?,
            );
        }
    } else if method == OLS {
        let coefficients = table_rows(table(result, "ols.coefficients")?, "term")?;
        if coefficients.len() != 2 {
            return Err("expected two coefficient rows".into());
        }
        let intercept = coefficients.get("(Intercept)").ok_or("intercept missing")?;
        let slope = coefficients.get("x").ok_or("slope missing")?;
        for (name, row, column) in [
            ("intercept", intercept, "estimate"),
            ("slope", slope, "estimate"),
            ("intercept_se", intercept, "standard_error"),
            ("slope_se", slope, "standard_error"),
        ] {
            values.insert(
                name.to_owned(),
                number(row.get(column).ok_or("coefficient value missing")?)?,
            );
        }
        let fit = table_rows(table(result, "ols.fit")?, "statistic")?;
        for (name, label) in [
            ("residual_df", "Residual degrees of freedom"),
            ("r_squared", "R squared"),
        ] {
            values.insert(
                name.to_owned(),
                number(
                    fit.get(label)
                        .and_then(|row| row.get("value"))
                        .ok_or("fit value missing")?,
                )?,
            );
        }
    } else {
        values = extract_all_numeric_tables(result)?;
        if method == "general.descriptives.frequencies" {
            let frequency_table = table(result, "descriptives.frequencies.1")?;
            let columns = array(field(frequency_table, "columns")?)?;
            let frequency_column = columns
                .iter()
                .position(|column| column.get("key").and_then(J::as_str) == Some("frequency"))
                .ok_or("frequency column missing")?;
            for (index, row) in array(field(frequency_table, "rows")?)?.iter().enumerate() {
                let cells = array(row)?;
                values.insert(
                    format!("frequency_{}", index + 1),
                    number(
                        cells
                            .get(frequency_column)
                            .ok_or("frequency row truncated")?,
                    )?,
                );
            }
        } else if method == "general.crosstabs.association" {
            let stats = table_rows(table(result, "crosstabs.association")?, "statistic")?;
            let pearson = stats
                .get("Pearson chi-square")
                .ok_or("Pearson chi-square row missing")?;
            for (target, source) in [
                ("pearson_statistic", "value"),
                ("pearson_df", "df"),
                ("pearson_p_value", "p_value"),
            ] {
                values.insert(
                    target.to_owned(),
                    number(pearson.get(source).ok_or("Pearson result cell missing")?)?,
                );
            }
        } else if method == "general.anova.twoway" {
            let effects = table_rows(table(result, "anova.twoway")?, "source")?;
            for (label, target) in [
                ("Factor A", "factor_a_f"),
                ("Factor B", "factor_b_f"),
                ("A × B", "interaction_f"),
            ] {
                values.insert(
                    target.to_owned(),
                    number(
                        effects
                            .get(label)
                            .and_then(|row| row.get("f_statistic"))
                            .ok_or("ANOVA effect F missing")?,
                    )?,
                );
            }
        } else if method == ANCOVA {
            let effect = table_rows(table(result, "anova.ancova.effect")?, "effect")?;
            if effect.len() != 1 {
                return Err("expected exactly one ANCOVA factor row".into());
            }
            let row = effect.values().next().ok_or("ANCOVA factor row missing")?;
            for (target, source) in [
                ("factor_df_effect", "df_effect"),
                ("factor_df_error", "df_error"),
                ("factor_sum_squares", "sum_squares"),
                ("factor_f_statistic", "f_statistic"),
                ("factor_p_value", "p_value"),
                ("partial_eta_squared", "partial_eta_squared"),
            ] {
                values.insert(
                    target.to_owned(),
                    number(row.get(source).ok_or("ANCOVA factor result cell missing")?)?,
                );
            }
        } else if method == MANOVA {
            let effect = table_rows(table(result, "anova.manova.pillai")?, "effect")?;
            if effect.len() != 1 {
                return Err("expected exactly one MANOVA factor row".into());
            }
            let row = effect.values().next().ok_or("MANOVA factor row missing")?;
            for key in [
                "pillai_trace",
                "approx_f",
                "df_effect",
                "df_error",
                "p_value",
                "n",
            ] {
                values.insert(
                    key.to_owned(),
                    number(row.get(key).ok_or("MANOVA result cell missing")?)?,
                );
            }
        }
    }
    Ok(values)
}

fn compare(
    fixture: &J,
    method: &str,
    values: &BTreeMap<String, f64>,
    extended_summary: bool,
) -> Res<Vec<J>> {
    let expected = object(field(fixture, "expected")?)?;
    let keys: Vec<&str> = match method {
        SUMMARY if extended_summary => SUMMARY_KEYS
            .iter()
            .chain(SUMMARY_EXTENDED_KEYS.iter())
            .copied()
            .collect(),
        SUMMARY => SUMMARY_KEYS.to_vec(),
        EXPLORE => EXPLORE_KEYS.to_vec(),
        OLS => OLS_KEYS.to_vec(),
        _ => expected.keys().map(String::as_str).collect(),
    };
    let expected_keys: BTreeSet<_> = expected.keys().map(String::as_str).collect();
    if keys.is_empty()
        || !keys
            .iter()
            .all(|key| expected_keys.contains(key) && values.contains_key(*key))
    {
        return Err("expected/actual key set mismatch".into());
    }
    let tolerance = field(fixture, "tolerance")?;
    let abs = number(field(tolerance, "abs")?)?;
    let rel = number(field(tolerance, "rel")?)?;
    if abs < 0.0 || rel < 0.0 {
        return Err("negative tolerance".into());
    }
    let mut differences = Vec::new();
    for key in keys {
        let target = number(expected.get(key).ok_or("missing expected")?)?;
        let actual = *values.get(key).ok_or("missing actual")?;
        let delta = (actual - target).abs();
        let bound = abs + rel * target.abs();
        if !actual.is_finite() || !delta.is_finite() || !bound.is_finite() {
            return Err("non-finite comparison".into());
        }
        if delta > bound {
            differences.push(obj([
                ("key".into(), J::string(key)),
                ("actual".into(), J::number_f64(actual)?),
                ("expected".into(), J::number_f64(target)?),
                ("difference".into(), J::number_f64(delta)?),
                ("tolerance".into(), J::number_f64(bound)?),
            ]));
        }
    }
    Ok(differences)
}

fn run_case(
    fixture: &J,
    method: &str,
    status: &str,
    extended_summary: bool,
) -> Res<(String, Vec<J>)> {
    let session = new_session();
    session.register_dataset(dataset(fixture)?)?;
    let request = if status == "planned" {
        obj([
            ("contract".into(), J::string("1.0")),
            ("method_id".into(), J::string(method)),
            ("dataset_id".into(), J::string("fixture")),
            ("profile".into(), J::string("neutral")),
            ("roles".into(), J::object()),
            ("options".into(), J::object()),
            ("seed".into(), J::number_u64(0)),
        ])
    } else {
        request(fixture, method)?
    };
    let job = session.run_method(&request.to_json())?;
    let poll = await_job(&job)?;
    if status == "planned" {
        if string(&poll, "state")? != "failed"
            || string(field(&poll, "error")?, "code")? != "E_METHOD_NOT_IMPLEMENTED"
        {
            return Err("planned method did not return E_METHOD_NOT_IMPLEMENTED".into());
        }
        return Ok(("not_implemented".into(), Vec::new()));
    }
    let differences = compare(
        fixture,
        method,
        &extract(method, &poll, extended_summary)?,
        extended_summary,
    )?;
    Ok((
        (if differences.is_empty() {
            "pass"
        } else {
            "fail"
        })
        .into(),
        differences,
    ))
}

fn execute(root: &Path, output: &Path, markdown: &Path) -> Res<bool> {
    let catalog = parse_json_value(&statforge::list_methods())?;
    let mut statuses = BTreeMap::new();
    let mut extended_summary = false;
    for method in array(field(&catalog, "methods")?)? {
        let id = string(method, "id")?;
        let status = string(method, "status")?;
        if id == SUMMARY {
            extended_summary = array(field(method, "references")?)?
                .iter()
                .any(|reference| {
                    reference.get("id").and_then(J::as_str) == Some(SUMMARY_REFERENCE_ID)
                });
        }
        if !matches!(status, "planned" | "implemented")
            || statuses.insert(id.to_owned(), status.to_owned()).is_some()
        {
            return Err("invalid or duplicate catalog method".into());
        }
    }
    if statuses.is_empty() {
        return Err("empty catalog".into());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            for item in fs::read_dir(entry.path())? {
                let item = item?;
                if item.file_type()?.is_file()
                    && item.path().extension().is_some_and(|s| s == "json")
                {
                    paths.push(item.path());
                }
            }
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err("no fixtures".into());
    }
    let mut cases = Vec::new();
    let mut per_method: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for path in paths {
        let relative = path
            .strip_prefix(root)?
            .to_str()
            .ok_or("invalid fixture path")?
            .to_owned();
        let raw = fs::read_to_string(&path)?;
        let fixture = parse_json_value(&raw)?;
        let method = string(&fixture, "method_id")?;
        if path
            .parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            != Some(method)
        {
            return Err("fixture directory does not match method ID".into());
        }
        let status = statuses
            .get(method)
            .ok_or("fixture method absent from catalog")?;
        let compare_extended_summary = method == SUMMARY && extended_summary;
        let outcome = run_case(&fixture, method, status, compare_extended_summary);
        let (state, differences, error) = match outcome {
            Ok((state, diffs)) => (state, diffs, None),
            Err(err) => ("fail".to_owned(), Vec::new(), Some(err.to_string())),
        };
        if state == "fail" {
            if let Some(error) = &error {
                eprintln!("{relative}: {error}");
            } else {
                eprintln!(
                    "{relative}: numerical differences {}",
                    J::array_from(differences.clone()).to_json()
                );
            }
        }
        *per_method
            .entry(method.to_owned())
            .or_default()
            .entry(state.clone())
            .or_default() += 1;
        let mut case = obj([
            ("fixture".into(), J::string(relative)),
            ("method_id".into(), J::string(method)),
            ("status".into(), J::string(state)),
            ("differences".into(), J::array_from(differences)),
        ]);
        if let Some(error) = error {
            case.insert("error", J::string(error));
        }
        cases.push(case);
    }
    let mut failures = Vec::new();
    for (id, status) in &statuses {
        if status == "implemented" && !per_method.contains_key(id) {
            failures.push(format!("{id}: implemented without fixture"));
        }
    }
    let mut rows = Vec::new();
    let mut lines = vec!["# Host Rust oracle harness".to_owned(), "".into(), "Real Rust JSON facade; planned means observed E_METHOD_NOT_IMPLEMENTED. Not JNI or all profiles.".into(), "".into(), "| Method | Status | Pass | Fail | Not implemented |".into(), "|---|---|---:|---:|---:|".into()];
    for (method, counts) in &per_method {
        let pass = *counts.get("pass").unwrap_or(&0);
        let fail = *counts.get("fail").unwrap_or(&0);
        let planned = *counts.get("not_implemented").unwrap_or(&0);
        let status = if fail > 0 || (pass > 0 && planned > 0) {
            "fail"
        } else if pass > 0 {
            "pass"
        } else {
            "not_implemented"
        };
        if status == "fail" {
            failures.push(format!(
                "{method}: {fail} cases failed or inconsistent statuses"
            ));
        }
        lines.push(format!(
            "| {} | {status} | {pass} | {fail} | {planned} |",
            method.replace('|', "\\|").replace(['\n', '\r'], " ")
        ));
        rows.push((
            method.clone(),
            obj([
                ("status".into(), J::string(status)),
                ("pass".into(), J::number_usize(pass)),
                ("fail".into(), J::number_usize(fail)),
                ("not_implemented".into(), J::number_usize(planned)),
            ]),
        ));
    }
    let report = obj([("schema".into(), J::string("statforge.rust-oracle-report.v1")), ("scope".into(), J::string("Real Rust facade and selected R fixtures; not Android JNI or full profile coverage")), ("cases".into(), J::array_from(cases)), ("methods".into(), obj(rows)), ("errors".into(), J::array_from(failures.iter().map(J::string)))]);
    fs::write(output, format!("{}\n", report.to_json()))?;
    fs::write(markdown, format!("{}\n", lines.join("\n")))?;
    println!("Rust facade oracle: {} methods with fixtures, {} failure(s); planned results not numerical passes", per_method.len(), failures.len());
    for failure in &failures {
        eprintln!("{failure}");
    }
    Ok(failures.is_empty())
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 4 {
        eprintln!("usage: statforge-oracle-harness FIXTURE_DIR OUTPUT_JSON OUTPUT_MD");
        std::process::exit(2);
    }
    match execute(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
    ) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(err) => {
            eprintln!("Rust oracle harness failed: {err}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_is_strict_on_difference_and_keys() {
        let fixture = parse_json_value(r#"{"expected":{"n":2,"missing":0,"mean":2,"sample_std_dev":1,"standard_error_mean":0.5,"min":1,"q1":1.5,"median":2,"q3":2.5,"max":3,"iqr":1},"tolerance":{"abs":1e-10,"rel":0}}"#).unwrap();
        let mut values: BTreeMap<String, f64> = object(field(&fixture, "expected").unwrap())
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), number(value).unwrap()))
            .collect();
        assert!(compare(&fixture, SUMMARY, &values, false)
            .unwrap()
            .is_empty());
        values.insert("mean".into(), 2.01);
        assert_eq!(compare(&fixture, SUMMARY, &values, false).unwrap().len(), 1);
        values.remove("mean");
        assert!(compare(&fixture, SUMMARY, &values, false).is_err());
    }

    #[test]
    fn extended_summary_comparison_uses_all_reference_fields() {
        let fixture = parse_json_value(r#"{"expected":{"n":4,"missing":0,"mean":3,"sample_std_dev":1,"standard_error_mean":0.5,"min":1,"q1":2,"median":3,"q3":4,"max":5,"iqr":2,"skewness":0.1,"excess_kurtosis":0.2,"standard_error_skewness":1.0,"standard_error_excess_kurtosis":2.0,"mean_ci_95_lower":2,"mean_ci_95_upper":4},"tolerance":{"abs":1e-10,"rel":0}}"#).unwrap();
        let mut values: BTreeMap<String, f64> = object(field(&fixture, "expected").unwrap())
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), number(value).unwrap()))
            .collect();
        assert!(compare(&fixture, SUMMARY, &values, true)
            .unwrap()
            .is_empty());
        values.insert("excess_kurtosis".into(), 0.21);
        assert_eq!(compare(&fixture, SUMMARY, &values, true).unwrap().len(), 1);
    }

    #[test]
    fn extractor_rejects_missing_duplicate_and_wrong_method() {
        let poll = parse_json_value(r#"{"state":"succeeded","result":{"method_id":"general.descriptives.summary","blocks":[{"type":"table","id":"descriptives.summary","columns":[{"key":"variable"}],"rows":[["z"]]}]}}"#).unwrap();
        assert!(extract(SUMMARY, &poll, false).is_err());
        assert!(extract(OLS, &poll, false).is_err());
        let duplicate =
            parse_json_value(r#"{"columns":[{"key":"variable"},{"key":"variable"}],"rows":[]}"#)
                .unwrap();
        assert!(table_rows(&duplicate, "variable").is_err());
    }

    #[test]
    fn datasets_reject_mixed_columns_and_mismatched_lengths() {
        let mixed = parse_json_value(r#"{"dataset":{"columns":{"x":["a",2]}}}"#).unwrap();
        assert!(dataset(&mixed).is_err());
        let mismatched =
            parse_json_value(r#"{"dataset":{"columns":{"x":[1,2],"y":[1]}}}"#).unwrap();
        assert!(dataset(&mismatched).is_err());
        let valid =
            parse_json_value(r#"{"dataset":{"columns":{"group":["a","b"],"y":[1,2]}}}"#).unwrap();
        assert!(dataset(&valid).is_ok());
    }
}
