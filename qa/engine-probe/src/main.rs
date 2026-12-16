//! Probe actual CORE entry points; output is always raw engine JSON.
use std::{env, error::Error, fs, io::{self, Read}, thread, time::{Duration, Instant}};
use stat_data::{Column, ColumnData, Dataset};
use statforge::{new_session, parse_json_value, Job};

fn await_job(job: &Job) -> Result<String, Box<dyn Error>> {
    let deadline = Instant::now() + Duration::from_secs(10);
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
    let success_repeat = await_job(repeat_job.as_ref())?;
    let planned_poll = await_job(planned_job.as_ref())?;
    let missing_error = match session.dataset_rows("missing", 0, 1, &[0]) {
        Ok(_) => return Err("missing dataset unexpectedly succeeded".into()),
        Err(err) => err.error_json,
    };
    println!(r#"{{"dataset_info":{},"rows":{},"validation":{},"planned_validation":{},"success_poll":{},"success_poll_repeat":{},"planned_poll":{},"missing_error":{}}}"#, info, rows, validation, planned_validation, success, success_repeat, planned_poll, missing_error);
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

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        println!("{}", statforge::list_methods());
        return Ok(());
    }
    if args.len() == 2 && args[1] == "contract-smoke" { return contract_smoke(); }
    if args.len() == 2 && args[1] == "script-smoke" { return script_smoke(); }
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
        let mut numeric = Vec::with_capacity(values.len());
        for value in values {
            if matches!(value, statforge::BridgeJsonValue::Null) { numeric.push(None); }
            else { numeric.push(Some(value.as_f64().ok_or("non-numeric data")?)); }
        }
        built.push(Column::new(name, ColumnData::F64(numeric))?);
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
