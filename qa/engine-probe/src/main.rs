//! Probe actual CORE entry points; output is always raw engine JSON.
use std::{env, error::Error, fs, io::{self, Read}, thread, time::{Duration, Instant}};
use stat_data::{Column, ColumnData, Dataset};
use statforge::{new_session, parse_json_value, Job};

fn await_job_for(job: &Job, timeout: Duration) -> Result<String, Box<dyn Error>> {
    let deadline = Instant::now() + timeout;
    loop {
        let raw = job.poll();
        let parsed = parse_json_value(&raw)?;
        match parsed.get("state").and_then(|v| v.as_str()) {
            Some("succeeded" | "failed" | "cancelled") => return Ok(raw),
            Some("queued" | "running") if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            Some("queued" | "running") => return Err("engine job timed out".into()),
            _ => return Err("invalid engine job state".into()),
        }
    }
}

fn await_job(job: &Job) -> Result<String, Box<dyn Error>> {
    await_job_for(job, Duration::from_secs(10))
}

// Exercise the same sample path as the Android smoke test without JNI. An empty
// catalog is explicitly NOT RUN; a listed but unusable sample is a failure.
fn sample_smoke() -> Result<(), Box<dyn Error>> {
    let catalog = parse_json_value(&statforge::list_sample_datasets())?;
    let items = catalog.as_array().ok_or("sample catalog is not an array")?;
    if items.is_empty() {
        println!(r#"{{"status":"not_run","reason":"sample catalog empty"}}"#);
        return Ok(());
    }
    if !items.iter().any(|item| item.get("id").and_then(|v| v.as_str()) == Some("sample.survey_likert_pls")) {
        return Err("nonempty sample catalog lacks required survey sample".into());
    }
    let session = new_session();
    let info = parse_json_value(&session.load_sample_dataset("sample.survey_likert_pls")?)?;
    let id = info.get("dataset_id").and_then(|v| v.as_str()).ok_or("sample dataset id missing")?;
    let columns = info.get("columns").and_then(|v| v.as_array()).ok_or("sample columns missing")?;
    let mut validated = None;
    for column in columns {
        let dtype = column.get("dtype").and_then(|v| v.as_str()).unwrap_or("");
        if dtype != "f64" && dtype != "i64" { continue; }
        let name = column.get("name").and_then(|v| v.as_str()).ok_or("column name missing")?;
        let request = format!(r#"{{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":{},"profile":"neutral","roles":{{"variables":[{}]}},"options":{{}},"seed":42}}"#,
            statforge::BridgeJsonValue::string(id).to_json(), statforge::BridgeJsonValue::string(name).to_json());
        let validation = parse_json_value(&session.validate_request(&request))?;
        if validation.get("ok").and_then(|v| v.as_bool()) == Some(true) {
            validated = Some(request);
            break;
        }
    }
    let request = validated.ok_or("no numeric sample column passed summary validation")?;
    let job = session.run_method(&request)?;
    let poll = await_job(job.as_ref())?;
    let result = parse_json_value(&poll)?;
    if result.get("state").and_then(|v| v.as_str()) != Some("succeeded") {
        return Err(format!("sample summary job did not succeed: {poll}").into());
    }
    let payload = result.get("result").ok_or("sample summary result missing")?;
    if payload.get("method_id").and_then(|v| v.as_str()) != Some("general.descriptives.summary") ||
        payload.get("blocks").and_then(|v| v.as_array()).map_or(true, |v| v.is_empty()) {
        return Err("sample summary has unexpected method or empty blocks".into());
    }
    println!(r#"{{"status":"passed","scope":"host sample summary; not JNI"}}"#);
    Ok(())
}

fn contract_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let column = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0)]))?;
    let dataset = Dataset::new("fixture", "Contract probe", 4, vec![column])?;
    let info = session.register_dataset(dataset)?;
    let rows = session.dataset_rows("fixture", 1, 3, &[0])?;
    let summary = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
    // Choose an actually planned method from the real catalog, not a fixed ID.
    let catalog = parse_json_value(&statforge::list_methods())?;
    let planned_id = catalog.get("methods").and_then(|v| v.as_array())
        .ok_or("catalog methods missing")?.iter()
        .find(|method| method.get("status").and_then(|v| v.as_str()) == Some("planned"))
        .and_then(|method| method.get("id")).and_then(|v| v.as_str())
        .ok_or("catalog has no planned method to test")?;
    let planned = format!(r#"{{"contract":"1.0","method_id":{},"dataset_id":"fixture","profile":"neutral","roles":{{}},"options":{{}},"seed":10}}"#,
        statforge::BridgeJsonValue::string(planned_id).to_json());
    let validation = session.validate_request(summary);
    let planned_validation = session.validate_request(&planned);
    let success_job = session.run_method(summary)?;
    let repeat_job = session.run_method(summary)?;
    let planned_job = session.run_method(&planned)?;
    let success = await_job(success_job.as_ref())?;
    let success_retained = success_job.poll();
    let success_repeat = await_job(repeat_job.as_ref())?;
    let planned_poll = await_job(planned_job.as_ref())?;
    let missing_error = match session.dataset_rows("missing", 0, 1, &[0]) {
        Ok(_) => return Err("missing dataset unexpectedly succeeded".into()),
        Err(err) => err.error_json,
    };
    println!(r#"{{"dataset_info":{},"rows":{},"validation":{},"planned_validation":{},"success_poll":{},"success_poll_retained":{},"success_poll_repeat":{},"planned_poll":{},"missing_error":{}}}"#, info, rows, validation, planned_validation, success, success_retained, success_repeat, planned_poll, missing_error);
    Ok(())
}


// Independent host contract probe: stable sort with both missing classes,
// aligned columns, rejected request and reversible history; not JNI.
fn dataset_sort_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(2.0), None, Some(99.0), Some(1.0), Some(2.0)]))?;
    let marker = Column::new("marker", ColumnData::F64(vec![Some(10.0), Some(11.0), Some(12.0), Some(13.0), Some(14.0)]))?;
    session.register_dataset(Dataset::new("fixture", "Sort probe", 5, vec![x, marker])?)?;
    let initialized = session.dataset_apply("fixture", r#"{"op":"set_user_missing","column":"x","values":[99.0]}"#)?;
    let before = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    let invalid = match session.dataset_apply("fixture", r#"{"op":"sort","column":"x","direction":"down"}"#) {
        Ok(_) => return Err("invalid sort direction was accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    let sorted_info = session.dataset_apply("fixture", r#"{"op":"sort","column":"x","direction":"desc"}"#)?;
    let sorted = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    let undo_info = session.dataset_undo("fixture")?;
    let undone = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    let redo_info = session.dataset_redo("fixture")?;
    let redone = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    let ascending_info = session.dataset_apply("fixture", r#"{"op":"sort","column":"x","direction":"asc"}"#)?;
    let ascending = session.dataset_rows("fixture", 0, 5, &[0, 1])?;
    println!(r#"{{"initialized":{initialized},"before":{before},"invalid":{invalid},"after_invalid":{after_invalid},"sorted_info":{sorted_info},"sorted":{sorted},"undo_info":{undo_info},"undone":{undone},"redo_info":{redo_info},"redone":{redone},"ascending_info":{ascending_info},"ascending":{ascending}}}"#);
    Ok(())
}


// Bounded independent multi-key sort fixture, including an active row mask
// and frequency weights. The checker holds a hand-derived permutation.
fn dataset_multi_sort_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let group = Column::new("group", ColumnData::Str(vec![Some("B".into()), Some("A".into()), Some("A".into()), Some("B".into()), None, Some("A".into()), Some("A".into()), None]))?;
    let score = Column::new("score", ColumnData::F64(vec![Some(4.0), Some(2.0), Some(2.0), None, Some(3.0), Some(99.0), Some(5.0), None]))?;
    let marker = Column::new("marker", ColumnData::F64((0..8).map(|v| Some(v as f64)).collect()))?;
    let freq = Column::new("freq", ColumnData::F64((1..9).map(|v| Some(v as f64)).collect()))?;
    session.register_dataset(Dataset::new("fixture", "Multi sort probe", 8, vec![group, score, marker, freq])?)?;
    session.dataset_apply("fixture", r#"{"op":"set_user_missing","column":"score","values":[99.0]}"#)?;
    session.dataset_apply("fixture", r#"{"op":"filter","column":"marker","comparison":"gte","value":2.0}"#)?;
    let initial = session.dataset_apply("fixture", r#"{"op":"weight","column":"freq"}"#)?;
    let before = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["marker"]},"options":{},"seed":15}"#;
    let before_poll = await_job(session.run_method(request)?.as_ref())?;
    let invalid = match session.dataset_apply("fixture", r#"{"op":"sort_by","keys":[{"column":"group","direction":"asc"},{"column":"group","direction":"desc"}]}"#) {
        Ok(_) => return Err("duplicate multi-sort key unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid_info = session.dataset_info("fixture")?;
    let after_invalid = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let sorted_info = session.dataset_apply("fixture", r#"{"op":"sort_by","keys":[{"column":"group","direction":"asc"},{"column":"score","direction":"desc"}]}"#)?;
    let sorted = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let sorted_poll = await_job(session.run_method(request)?.as_ref())?;
    let undo_info = session.dataset_undo("fixture")?;
    let undone = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let undone_poll = await_job(session.run_method(request)?.as_ref())?;
    let redo_info = session.dataset_redo("fixture")?;
    let redone = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let redone_poll = await_job(session.run_method(request)?.as_ref())?;
    let reverse_info = session.dataset_apply("fixture", r#"{"op":"sort_by","keys":[{"column":"group","direction":"desc"},{"column":"score","direction":"asc"}]}"#)?;
    let reverse = session.dataset_rows("fixture", 0, 8, &[0, 1, 2, 3])?;
    let reverse_poll = await_job(session.run_method(request)?.as_ref())?;
    println!(r#"{{"initial":{initial},"before":{before},"before_poll":{before_poll},"invalid":{invalid},"after_invalid_info":{after_invalid_info},"after_invalid":{after_invalid},"sorted_info":{sorted_info},"sorted":{sorted},"sorted_poll":{sorted_poll},"undo_info":{undo_info},"undone":{undone},"undone_poll":{undone_poll},"redo_info":{redo_info},"redone":{redone},"redone_poll":{redone_poll},"reverse_info":{reverse_info},"reverse":{reverse},"reverse_poll":{reverse_poll}}}"#);
    Ok(())
}

// Probe grouped summaries when the split transform exists. The planned path is
// explicit and independently checked; it is never a successful grouped test.
fn dataset_split_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let group = Column::new("region", ColumnData::Str(vec![
        Some("A".to_owned()), Some("A".to_owned()), Some("A".to_owned()),
        Some("B".to_owned()), Some("B".to_owned()), Some("B".to_owned()),
        None, None, None,
    ]))?;
    let x = Column::new("x", ColumnData::F64(vec![
        Some(1.0), Some(2.0), Some(4.0), Some(10.0), Some(20.0), Some(30.0),
        Some(3.0), Some(6.0), Some(9.0),
    ]))?;
    session.register_dataset(Dataset::new("fixture", "Split probe", 9, vec![group, x])?)?;
    let initial = session.dataset_info("fixture")?;
    let before = session.dataset_rows("fixture", 0, 9, &[0, 1])?;
    let request = r#"{"op":"split","columns":["region"]}"#;
    let applied = match session.dataset_apply("fixture", request) {
        Ok(info) => info,
        Err(error) => {
            let current = session.dataset_info("fixture")?;
            let after = session.dataset_rows("fixture", 0, 9, &[0, 1])?;
            println!(r#"{{"status":"not_implemented","error":{},"initial":{initial},"current":{current},"before":{before},"after":{after}}}"#, error.error_json);
            return Ok(());
        }
    };
    let invalid = match session.dataset_apply("fixture", r#"{"op":"split","columns":["region","region"]}"#) {
        Ok(_) => return Err("duplicate split columns unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid = session.dataset_info("fixture")?;
    let summary = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":99}"#;
    let poll = await_job(session.run_method(summary)?.as_ref())?;
    let repeat = await_job(session.run_method(summary)?.as_ref())?;
    let undone = session.dataset_undo("fixture")?;
    let redone = session.dataset_redo("fixture")?;
    let after = session.dataset_rows("fixture", 0, 9, &[0, 1])?;
    println!(r#"{{"status":"executed","initial":{initial},"applied":{applied},"invalid":{invalid},"after_invalid":{after_invalid},"poll":{poll},"repeat":{repeat},"undone":{undone},"redone":{redone},"before":{before},"after":{after}}}"#);
    Ok(())
}

// Separate fixture to exercise both system- and user-missing selection.
fn filter_group_missing_smoke() -> Result<String, Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(1.0), None, Some(-99.0), Some(4.0), Some(5.0), Some(6.0)]))?;
    let group = Column::new("group", ColumnData::Str(vec![Some("A".into()), Some("A".into()), Some("A".into()), Some("B".into()), Some("B".into()), None]))?;
    let marker = Column::new("marker", ColumnData::F64((0..6).map(|v| Some(v as f64)).collect()))?;
    session.register_dataset(Dataset::new("fixture", "Filter missing probe", 6, vec![x, group, marker])?)?;
    let initial = session.dataset_apply("fixture", r#"{"op":"set_user_missing","column":"x","values":[-99.0]}"#)?;
    let before = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["marker"]},"options":{},"seed":11}"#;
    let or_info = session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"or","conditions":[{"column":"x","comparison":"is_missing"},{"column":"group","comparison":"eq","value":"B"}]}"#)?;
    let or_poll = await_job(session.run_method(request)?.as_ref())?;
    let and_info = session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"ne","value":-99.0},{"column":"group","comparison":"ne","value":"B"}]}"#)?;
    let and_poll = await_job(session.run_method(request)?.as_ref())?;
    let invalid = match session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"eq","value":"bad"},{"column":"group","comparison":"eq","value":"A"}]}"#) {
        Ok(_) => return Err("type-mismatched group unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid = session.dataset_info("fixture")?;
    let invalid_rows = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let invalid_poll = await_job(session.run_method(request)?.as_ref())?;
    let undone = session.dataset_undo("fixture")?;
    let undone_poll = await_job(session.run_method(request)?.as_ref())?;
    let redone = session.dataset_redo("fixture")?;
    let redone_poll = await_job(session.run_method(request)?.as_ref())?;
    let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    Ok(format!(r#"{{"initial":{initial},"before":{before},"or_info":{or_info},"or_poll":{or_poll},"and_info":{and_info},"and_poll":{and_poll},"invalid":{invalid},"after_invalid":{after_invalid},"invalid_rows":{invalid_rows},"invalid_poll":{invalid_poll},"undone":{undone},"undone_poll":{undone_poll},"redone":{redone},"redone_poll":{redone_poll},"after":{after}}}"#))
}

// Independent bounded compound-selection probe. Hand-computed selected
// samples are checked separately; dataset_rows must remain a raw view.
fn filter_group_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0), None]))?;
    let group = Column::new("group", ColumnData::Str(vec![Some("A".into()), Some("B".into()), Some("A".into()), Some("B".into()), None, Some("A".into())]))?;
    session.register_dataset(Dataset::new("fixture", "Filter group probe", 6, vec![x, group])?)?;
    let initial = session.dataset_info("fixture")?;
    let before = session.dataset_rows("fixture", 0, 6, &[0, 1])?;
    let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":11}"#;
    let and_info = session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gte","value":2.0},{"column":"group","comparison":"eq","value":"A"}]}"#)?;
    let and_poll = await_job(session.run_method(request)?.as_ref())?;
    let or_info = session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"or","conditions":[{"column":"x","comparison":"gte","value":4.0},{"column":"group","comparison":"eq","value":"A"}]}"#)?;
    let or_poll = await_job(session.run_method(request)?.as_ref())?;
    let invalid = match session.dataset_apply("fixture", r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gte","value":2.0}]}"#) {
        Ok(_) => return Err("single-condition group unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid = session.dataset_info("fixture")?;
    let invalid_rows = session.dataset_rows("fixture", 0, 6, &[0, 1])?;
    let invalid_poll = await_job(session.run_method(request)?.as_ref())?;
    let undone = session.dataset_undo("fixture")?;
    let undone_poll = await_job(session.run_method(request)?.as_ref())?;
    let redone = session.dataset_redo("fixture")?;
    let redone_poll = await_job(session.run_method(request)?.as_ref())?;
    let after = session.dataset_rows("fixture", 0, 6, &[0, 1])?;
    let missing = filter_group_missing_smoke()?;
    println!(r#"{{"missing_fixture":{missing},"initial":{initial},"before":{before},"and_info":{and_info},"and_poll":{and_poll},"or_info":{or_info},"or_poll":{or_poll},"invalid":{invalid},"after_invalid":{after_invalid},"invalid_rows":{invalid_rows},"invalid_poll":{invalid_poll},"undone":{undone},"undone_poll":{undone_poll},"redone":{redone},"redone_poll":{redone_poll},"after":{after}}}"#);
    Ok(())
}

// Independently test simultaneous split grouping and replicated frequency weights.
fn dataset_split_weight_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let group = Column::new("region", ColumnData::Str(vec![Some("A".into()), Some("A".into()),
        Some("B".into()), Some("B".into()), None, None]))?;
    let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(3.0), Some(10.0), Some(20.0), Some(4.0), Some(8.0)]))?;
    let weight = Column::new("freq", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(1.0), Some(1.0), Some(2.0), Some(1.0)]))?;
    session.register_dataset(Dataset::new("fixture", "Split weight probe", 6, vec![group, x, weight])?)?;
    let initial = session.dataset_info("fixture")?;
    let before = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let split = match session.dataset_apply("fixture", r#"{"op":"split","columns":["region"]}"#) {
        Ok(info) => info,
        Err(error) => {
            let current = session.dataset_info("fixture")?;
            let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
            println!(r#"{{"status":"split_planned","initial":{initial},"current":{current},"error":{},"before":{before},"after":{after}}}"#, error.error_json);
            return Ok(());
        }
    };
    let weighted = match session.dataset_apply("fixture", r#"{"op":"weight","column":"freq"}"#) {
        Ok(info) => info,
        Err(error) => {
            let current = session.dataset_info("fixture")?;
            let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
            println!(r#"{{"status":"weight_planned","initial":{initial},"split":{split},"current":{current},"error":{},"before":{before},"after":{after}}}"#, error.error_json);
            return Ok(());
        }
    };
    let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":99}"#;
    let poll = await_job(session.run_method(request)?.as_ref())?;
    let repeat = await_job(session.run_method(request)?.as_ref())?;
    let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    println!(r#"{{"status":"executed","initial":{initial},"split":{split},"weighted":{weighted},"before":{before},"after":{after},"poll":{poll},"repeat":{repeat}}}"#);
    Ok(())
}

// Exercise delimited export and a blocked publish in a caller-owned temporary directory.
fn dataset_export_smoke(directory: &str) -> Result<(), Box<dyn Error>> {
    let root = std::path::Path::new(directory);
    let session = new_session();
    let text = Column::new("text", ColumnData::Str(vec![Some("a,b".into()), Some("line\nx".into()), None, Some("".into())]))?;
    let number = Column::new("value", ColumnData::I64(vec![Some(1), Some(2), None, Some(4)]))?;
    session.register_dataset(Dataset::new("fixture", "Export probe", 4, vec![text, number])?)?;
    let before = session.dataset_info("fixture")?;
    let csv_path = root.join("export.csv");
    let tsv_path = root.join("export.tsv");
    fs::write(&csv_path, "old csv")?;
    fs::write(&tsv_path, "old tsv")?;
    let csv_path = csv_path.to_str().ok_or("non-UTF-8 CSV path")?;
    let tsv_path = tsv_path.to_str().ok_or("non-UTF-8 TSV path")?;
    let csv = session.dataset_save("fixture", csv_path, "CSV")?;
    let tsv = session.dataset_save("fixture", tsv_path, "tsv")?;
    let csv_text = fs::read_to_string(csv_path)?;
    let tsv_text = fs::read_to_string(tsv_path)?;
    let blocked_path = root.join("blocked.csv");
    fs::create_dir(&blocked_path)?;
    fs::write(blocked_path.join("marker"), "preserve")?;
    let blocked = match session.dataset_save("fixture", blocked_path.to_str().ok_or("non-UTF-8 blocked path")?, "csv") {
        Ok(_) => return Err("export to non-empty directory unexpectedly succeeded".into()),
        Err(error) => error.error_json,
    };
    let marker = fs::read_to_string(blocked_path.join("marker"))?;
    let after = session.dataset_info("fixture")?;
    let mut entries = fs::read_dir(root)?.map(|item| {
        let name = item?.file_name().into_string().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-UTF-8 filename"))?;
        Ok::<_, io::Error>(statforge::BridgeJsonValue::string(&name).to_json())
    }).collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    println!(r#"{{"before":{before},"after":{after},"csv":{csv},"tsv":{tsv},"csv_text":{},"tsv_text":{},"blocked":{blocked},"marker":{},"entries":[{}]}}"#,
        statforge::BridgeJsonValue::string(&csv_text).to_json(), statforge::BridgeJsonValue::string(&tsv_text).to_json(),
        statforge::BridgeJsonValue::string(&marker).to_json(), entries.join(","));
    Ok(())
}

// Bounded facade probe for sample-standardized zscore and power parsing.
// Hand-derived expected values live in the independent Python checker.
fn dataset_compute_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(-2.0), Some(0.0), Some(2.0), None]))?;
    session.register_dataset(Dataset::new("fixture", "Compute probe", 4, vec![x])?)?;
    let initial = session.dataset_info("fixture")?;
    let before = session.dataset_rows("fixture", 0, 4, &[0])?;
    let zscore = session.dataset_apply("fixture", r#"{"op":"compute","new_column":"z","expression":"zscore(x)"}"#)?;
    let square = session.dataset_apply("fixture", r#"{"op":"compute","new_column":"square","expression":"x^2"}"#)?;
    let power = session.dataset_apply("fixture", r#"{"op":"compute","new_column":"power","expression":"2^3^2"}"#)?;
    let computed = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3])?;
    let invalid = match session.dataset_apply("fixture", r#"{"op":"compute","new_column":"bad","expression":"x^^2"}"#) {
        Ok(_) => return Err("malformed compute unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid_info = session.dataset_info("fixture")?;
    let after_invalid = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3])?;
    let undone_info = session.dataset_undo("fixture")?;
    let undone = session.dataset_rows("fixture", 0, 4, &[0, 1, 2])?;
    let redone_info = session.dataset_redo("fixture")?;
    let redone = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3])?;
    let lagged_info = session.dataset_apply("fixture", r#"{"op":"compute","new_column":"lag2","expression":"lag(x,2)"}"#)?;
    let lagged = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3, 4])?;
    let invalid_lag = match session.dataset_apply("fixture", r#"{"op":"compute","new_column":"bad_lag","expression":"lag(x,0)"}"#) {
        Ok(_) => return Err("zero lag offset unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid_lag_info = session.dataset_info("fixture")?;
    let after_invalid_lag = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3, 4])?;
    let max_lag_info = session.dataset_apply("fixture", r#"{"op":"compute","new_column":"lag_max","expression":"lag(x,1000000)"}"#)?;
    let max_lag = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3, 4, 5])?;
    let too_large = match session.dataset_apply("fixture", r#"{"op":"compute","new_column":"bad_large","expression":"lag(x,1000001)"}"#) {
        Ok(_) => return Err("over-limit lag offset unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_too_large_info = session.dataset_info("fixture")?;
    let after_too_large = session.dataset_rows("fixture", 0, 4, &[0, 1, 2, 3, 4, 5])?;
    println!(r#"{{"initial":{initial},"before":{before},"zscore":{zscore},"square":{square},"power":{power},"computed":{computed},"invalid":{invalid},"after_invalid_info":{after_invalid_info},"after_invalid":{after_invalid},"undone_info":{undone_info},"undone":{undone},"redone_info":{redone_info},"redone":{redone},"lagged_info":{lagged_info},"lagged":{lagged},"invalid_lag":{invalid_lag},"after_invalid_lag_info":{after_invalid_lag_info},"after_invalid_lag":{after_invalid_lag},"max_lag_info":{max_lag_info},"max_lag":{max_lag},"too_large":{too_large},"after_too_large_info":{after_too_large_info},"after_too_large":{after_too_large}}}"#);
    Ok(())
}

// Independent host check of a small frequency-weight fixture. Planned remains
// distinct from executed; no claim about Android JNI or other weight kinds.
fn dataset_weight_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(0.0), Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)]))?;
    let y = Column::new("y", ColumnData::F64(vec![Some(1.0), Some(4.0), Some(10.0), Some(20.0), None, Some(42.0)]))?;
    let frequency = Column::new("freq", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(1.0), Some(0.0), Some(1.0), None]))?;
    session.register_dataset(Dataset::new("fixture", "Frequency probe", 6, vec![x, y, frequency])?)?;
    let initial = session.dataset_info("fixture")?;
    let before = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let applied = match session.dataset_apply("fixture", r#"{"op":"weight","column":"freq"}"#) {
        Ok(info) => info,
        Err(error) => {
            let current = session.dataset_info("fixture")?;
            let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
            println!(r#"{{"status":"not_implemented","error":{},"initial":{initial},"current":{current},"before":{before},"after":{after}}}"#, error.error_json);
            return Ok(());
        }
    };
    let invalid = match session.dataset_apply("fixture", r#"{"op":"edit_cell","column":"freq","row":0,"value":0.5}"#) {
        Ok(_) => return Err("fractional active frequency unexpectedly accepted".into()),
        Err(error) => error.error_json,
    };
    let after_invalid = session.dataset_info("fixture")?;
    let summary_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"fixture","profile":"neutral","roles":{"variables":["y"]},"options":{},"seed":99}"#;
    let ols_request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"fixture","profile":"neutral","roles":{"dependent":["y"],"predictors":["x"]},"options":{"include_intercept":true},"seed":99}"#;
    let summary = await_job(session.run_method(summary_request)?.as_ref())?;
    let ols = await_job(session.run_method(ols_request)?.as_ref())?;
    let undone = session.dataset_undo("fixture")?;
    let redone = session.dataset_redo("fixture")?;
    let after = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let filtered_info = session.dataset_apply("fixture", r#"{"op":"filter","column":"x","comparison":"gt","value":0.0}"#)?;
    let filtered_rows = session.dataset_rows("fixture", 0, 6, &[0, 1, 2])?;
    let filtered = await_job(session.run_method(summary_request)?.as_ref())?;
    println!(r#"{{"status":"executed","initial":{initial},"applied":{applied},"invalid":{invalid},"after_invalid":{after_invalid},"summary":{summary},"ols":{ols},"undone":{undone},"redone":{redone},"before":{before},"after":{after},"filtered_info":{filtered_info},"filtered_rows":{filtered_rows},"filtered":{filtered}}}"#);
    Ok(())
}

fn planned_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let column = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(4.0)]))?;
    session.register_dataset(Dataset::new("fixture", "Planned probe", 3, vec![column])?)?;
    let catalog = parse_json_value(&statforge::list_methods())?;
    let methods = catalog.get("methods").and_then(|v| v.as_array()).ok_or("catalog methods missing")?;
    let mut records = Vec::new();
    for method in methods {
        if method.get("status").and_then(|v| v.as_str()) != Some("planned") { continue; }
        let id = method.get("id").and_then(|v| v.as_str()).ok_or("planned method ID missing")?;
        let encoded = statforge::BridgeJsonValue::string(id).to_json();
        let request = format!(r#"{{"contract":"1.0","method_id":{encoded},"dataset_id":"fixture","profile":"neutral","roles":{{}},"options":{{}},"seed":10}}"#);
        let validation = session.validate_request(&request);
        let job = session.run_method(&request)?;
        let poll = await_job(job.as_ref())?;
        records.push(format!(r#"{{"id":{encoded},"validation":{validation},"poll":{poll}}}"#));
    }
    println!("[{}]", records.join(","));
    Ok(())
}


fn script_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let column = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(4.0)]))?;
    session.register_dataset(Dataset::new("fixture", "Script probe", 3, vec![column])?)?;
    let job = session.run_script("stata", "summarize x", "fixture")?;
    println!("{}", await_job(job.as_ref())?);
    Ok(())
}

// Exercise the documented read-only, fail-fast batch semantics through the public facade.
fn script_semantics() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]))?;
    let y = Column::new("y", ColumnData::F64(vec![Some(3.0), Some(5.0), Some(6.0), Some(9.0)]))?;
    session.register_dataset(Dataset::new("fixture", "Script semantics", 4, vec![x, y])?)?;
    let before = session.dataset_rows("fixture", 0, 4, &[0, 1])?;
    let success_job = session.run_script("stata", "summarize x\n\nregress y x", "fixture")?;
    let success = await_job(success_job.as_ref())?;
    let after_success = session.dataset_rows("fixture", 0, 4, &[0, 1])?;
    let failure_job = session.run_script("stata", "summarize x\nregress y missing_predictor", "fixture")?;
    let failure = await_job(failure_job.as_ref())?;
    let after_failure = session.dataset_rows("fixture", 0, 4, &[0, 1])?;
    let parse_error = match session.run_script("stata", "not_a_supported_command x", "fixture") {
        Ok(_) => return Err("unsupported script unexpectedly accepted".into()),
        Err(err) => err.error_json,
    };
    println!(r#"{{"before":{before},"success":{success},"after_success":{after_success},"failure":{failure},"after_failure":{after_failure},"parse_error":{parse_error}}}"#);
    Ok(())
}

// Independent host coverage for the column-profile and table-export entry
// points. Expected values are checked by qa/contract-tests/check_profile_export.py;
// this probe only returns raw engine responses.
fn profile_export_smoke() -> Result<(), Box<dyn Error>> {
    let session = new_session();
    let score = Column::new(
        "score",
        ColumnData::F64(vec![Some(1.0), None, Some(3.0), Some(99.0)]),
    )?;
    let group = Column::new(
        "group",
        ColumnData::Str(vec![
            Some("red".to_owned()),
            Some("blue".to_owned()),
            Some("red".to_owned()),
            None,
        ]),
    )?;
    session.register_dataset(Dataset::new(
        "profile-v1",
        "Profile probe",
        4,
        vec![score, group],
    )?)?;
    session.dataset_apply(
        "profile-v1",
        r#"{"op":"set_user_missing","column":"score","values":[99.0]}"#,
    )?;
    session.dataset_apply(
        "profile-v1",
        r#"{"op":"set_user_missing","column":"group","values":["blue"]}"#,
    )?;
    let before = session.dataset_info("profile-v1")?;
    let before_rows = session.dataset_rows("profile-v1", 0, 4, &[0, 1])?;
    let score_profile = session.dataset_column_profile("profile-v1", 0)?;
    let group_profile = session.dataset_column_profile("profile-v1", 1)?;
    let invalid_column = match session.dataset_column_profile("profile-v1", 99) {
        Ok(_) => return Err("invalid column index unexpectedly succeeded".into()),
        Err(error) => error.error_json,
    };
    let table = r#"{
        "columns": [
            {"key":"value","label":"Nilai, Δ","align":"right","format":"text","decimals":0},
            {"key":"name","label":"東京","align":"left","format":"text","decimals":0}
        ],
        "rows": [["a,b","café"],["<script>","x\"y"]]
    }"#;
    let csv = session.export_table(table, "csv")?;
    let html = session.export_table(table, "html")?;
    let latex_booktabs = session.export_table(table, "latex_booktabs")?;
    let unsupported = match session.export_table(table, "pdf") {
        Ok(_) => return Err("unsupported table format unexpectedly succeeded".into()),
        Err(error) => error.error_json,
    };
    let invalid_table = match session.export_table(
        r#"{"columns":[{"key":"value"}],"rows":[[1,2]]}"#,
        "csv",
    ) {
        Ok(_) => return Err("row width mismatch unexpectedly succeeded".into()),
        Err(error) => error.error_json,
    };
    let after = session.dataset_info("profile-v1")?;
    let after_rows = session.dataset_rows("profile-v1", 0, 4, &[0, 1])?;
    println!(r#"{{"score":{score_profile},"group":{group_profile},"invalid_column":{invalid_column},"csv":{csv},"html":{html},"latex_booktabs":{latex_booktabs},"unsupported":{unsupported},"invalid_table":{invalid_table},"before":{before},"after":{after},"before_rows":{before_rows},"after_rows":{after_rows}}}"#);
    Ok(())
}

fn performance_probe() -> Result<(), Box<dyn Error>> {
    const ROWS: usize = 100_000;
    const COLS: usize = 30;
    let mut columns = Vec::with_capacity(COLS);
    let mut names = Vec::with_capacity(COLS);
    for index in 0..COLS {
        let name = format!("x{index}");
        let values = (0..ROWS).map(|row| Some((row % 997) as f64 + index as f64)).collect();
        columns.push(Column::new(name.clone(), ColumnData::F64(values))?);
        names.push(statforge::BridgeJsonValue::string(name).to_json());
    }
    let session = new_session();
    session.register_dataset(Dataset::new("perf", "Performance", ROWS, columns)?)?;
    let request = format!(r#"{{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"perf","profile":"neutral","roles":{{"variables":[{}]}},"options":{{}},"seed":42}}"#, names.join(","));
    let start = Instant::now();
    let job = session.run_method(&request)?;
    let poll = await_job_for(job.as_ref(), Duration::from_secs(120))?;
    let duration_ms = start.elapsed().as_secs_f64() * 1000.0;
    let result = parse_json_value(&poll)?;
    if result.get("state").and_then(|v| v.as_str()) != Some("succeeded") {
        return Err(format!("benchmark job failed: {poll}").into());
    }
    let cancel_job = session.run_method(&request)?;
    let cancel_start = Instant::now();
    cancel_job.cancel();
    let cancel_poll = await_job(cancel_job.as_ref())?;
    let cancel_ms = cancel_start.elapsed().as_secs_f64() * 1000.0;
    let cancelled = parse_json_value(&cancel_poll)?;
    if cancelled.get("state").and_then(|v| v.as_str()) != Some("cancelled") {
        return Err(format!("benchmark cancellation did not cancel: {cancel_poll}").into());
    }
    if cancelled.get("error").and_then(|v| v.get("code")).and_then(|v| v.as_str()) != Some("E_CANCELLED") {
        return Err("cancelled job did not return E_CANCELLED".into());
    }
    if cancel_ms > 1000.0 { return Err(format!("cancellation took {cancel_ms:.3}ms (>1000ms)").into()); }
    let status = fs::read_to_string("/proc/self/status")?;
    let peak_rss_kib: u64 = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|tail| tail.split_whitespace().next()).ok_or("VmHWM unavailable")?.parse()?;
    println!(r#"{{"rows":{ROWS},"columns":{COLS},"duration_ms":{duration_ms:.3},"cancel_ms":{cancel_ms:.3},"peak_rss_kib":{peak_rss_kib}}}"#);
    Ok(())
}


// Exercise bounded session-bound project archives. The independent Python
// standard library constructs the archive variants; it never extracts them.
fn project_archive_smoke(dir: &str, generator: &str) -> Result<(), Box<dyn Error>> {
    let root = std::path::Path::new(dir);
    let session = new_session();
    let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]))?;
    let y = Column::new("y", ColumnData::F64(vec![Some(6.0), Some(6.5), Some(7.0), Some(7.5)]))?;
    session.register_dataset(Dataset::new("fixture", "Archive probe", 4, vec![x, y])?)?;
    let before = session.dataset_info("fixture")?;
    let before_rows = session.dataset_rows("fixture", 0, 4, &[0, 1])?;
    let request = r#"{"contract":"1.0","project_id":"platform-probe","name":"Platform probe","dataset":{"dataset_id":"fixture","revision":0},"model":{"constructs":[{"id":"a","name":"A","mode":"reflective","indicators":["x"]},{"id":"b","name":"B","mode":"formative","indicators":["y"]}],"paths":[{"from":"a","to":"b"}],"moderations":[],"layout":{}}}"#;
    let original = root.join("original.sforge");
    let saved = session.project_save(original.to_str().ok_or("invalid path")?, request)?;
    let original_open = session.project_open(original.to_str().ok_or("invalid path")?)?;
    let status = std::process::Command::new("python3").arg(generator).arg(dir).status()?;
    if !status.success() { return Err("independent ZIP producer failed".into()); }
    let regular = session.project_open(root.join("regular.sforge").to_str().ok_or("invalid path")?)?;
    let mut errors = Vec::new();
    for name in ["symlink.sforge", "traversal.sforge"] {
        let path = root.join(name);
        match session.project_open(path.to_str().ok_or("invalid path")?) {
            Ok(_) => return Err(format!("unsafe archive accepted: {name}").into()),
            Err(error) => errors.push(error.error_json),
        }
    }
    let after = session.dataset_info("fixture")?;
    let after_rows = session.dataset_rows("fixture", 0, 4, &[0, 1])?;
    println!(r#"{{"before":{before},"after":{after},"before_rows":{before_rows},"after_rows":{after_rows},"saved":{saved},"original":{original_open},"regular":{regular},"symlink":{},"traversal":{}}}"#, errors[0], errors[1]);
    Ok(())
}

fn fixture_column(
    name: &str,
    values: &[statforge::BridgeJsonValue],
) -> Result<Column, Box<dyn Error>> {
    #[derive(Clone, Copy)]
    enum Kind {
        Number,
        Text,
        Boolean,
    }

    let kind = values
        .iter()
        .find(|value| !matches!(value, statforge::BridgeJsonValue::Null))
        .map(|value| {
            if value.as_f64().is_some() {
                Kind::Number
            } else if value.as_str().is_some() {
                Kind::Text
            } else if value.as_bool().is_some() {
                Kind::Boolean
            } else {
                Kind::Number
            }
        })
        .unwrap_or(Kind::Number);
    let data = match kind {
        Kind::Number => ColumnData::F64(
            values
                .iter()
                .map(|value| {
                    if matches!(value, statforge::BridgeJsonValue::Null) {
                        Ok(None)
                    } else {
                        value
                            .as_f64()
                            .map(Some)
                            .ok_or("mixed or unsupported fixture column types")
                    }
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        Kind::Text => ColumnData::Str(
            values
                .iter()
                .map(|value| {
                    if matches!(value, statforge::BridgeJsonValue::Null) {
                        Ok(None)
                    } else {
                        value
                            .as_str()
                            .map(|text| Some(text.to_owned()))
                            .ok_or("mixed or unsupported fixture column types")
                    }
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        Kind::Boolean => ColumnData::Bool(
            values
                .iter()
                .map(|value| {
                    if matches!(value, statforge::BridgeJsonValue::Null) {
                        Ok(None)
                    } else {
                        value
                            .as_bool()
                            .map(Some)
                            .ok_or("mixed or unsupported fixture column types")
                    }
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
    };
    Ok(Column::new(name.to_owned(), data)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        println!("{}", statforge::list_methods());
        return Ok(());
    }
    if args.len() == 2 && args[1] == "sample-smoke" { return sample_smoke(); }
    if args.len() == 2 && args[1] == "contract-smoke" { return contract_smoke(); }
    if args.len() == 2 && args[1] == "script-smoke" { return script_smoke(); }
    if args.len() == 2 && args[1] == "script-semantics" { return script_semantics(); }
    if args.len() == 2 && args[1] == "planned-smoke" { return planned_smoke(); }
    if args.len() == 2 && args[1] == "dataset-multi-sort-smoke" { return dataset_multi_sort_smoke(); }
    if args.len() == 2 && args[1] == "dataset-sort-smoke" { return dataset_sort_smoke(); }
    if args.len() == 2 && args[1] == "filter-group-smoke" { return filter_group_smoke(); }
    if args.len() == 2 && args[1] == "dataset-split-smoke" { return dataset_split_smoke(); }
    if args.len() == 2 && args[1] == "dataset-weight-smoke" { return dataset_weight_smoke(); }
    if args.len() == 2 && args[1] == "dataset-split-weight-smoke" { return dataset_split_weight_smoke(); }
    if args.len() == 2 && args[1] == "dataset-compute-smoke" { return dataset_compute_smoke(); }
    if args.len() == 2 && args[1] == "profile-export-smoke" { return profile_export_smoke(); }
    if args.len() == 4 && args[1] == "project-archive-smoke" { return project_archive_smoke(&args[2], &args[3]); }
    if args.len() == 3 && args[1] == "dataset-export-smoke" { return dataset_export_smoke(&args[2]); }
    if args.len() == 2 && args[1] == "performance" { return performance_probe(); }
    if args.len() != 3 || args[1] != "run-fixture" {
        return Err("usage: statforge-catalog-probe [run-fixture FIXTURE]".into());
    }
    let fixture = parse_json_value(&fs::read_to_string(&args[2])?)?;
    let columns = fixture.get("dataset").and_then(|v| v.get("columns"))
        .and_then(|v| v.as_object()).ok_or("missing dataset columns")?;
    let mut built = Vec::new();
    let mut row_count = None;
    for (name, values) in columns {
        let values = values.as_array().ok_or("column must be an array")?;
        if let Some(expected) = row_count {
            if expected != values.len() { return Err("inconsistent row count".into()); }
        } else { row_count = Some(values.len()); }
        built.push(fixture_column(name, values)?);
    }
    let dataset = Dataset::new("fixture", "Oracle fixture", row_count.ok_or("empty dataset")?, built)?;
    let session = new_session();
    session.register_dataset(dataset)?;
    let mut request = String::new();
    io::stdin().read_to_string(&mut request)?;
    let job = session.run_method(&request)?;
    println!("{}", await_job(&job)?);
    Ok(())
}
