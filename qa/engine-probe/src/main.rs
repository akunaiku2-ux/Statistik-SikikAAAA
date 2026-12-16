//! Probe actual CORE entry points; output is always raw engine JSON.
use std::{env, error::Error, fs, io::{self, Read}, thread, time::{Duration, Instant}};
use stat_data::{Column, ColumnData, Dataset};
use statforge::{new_session, parse_json_value};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        println!("{}", statforge::list_methods());
        return Ok(());
    }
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
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let raw = job.poll();
        let parsed = parse_json_value(&raw)?;
        match parsed.get("state").and_then(|v| v.as_str()) {
            Some("succeeded" | "failed" | "cancelled") => { println!("{raw}"); return Ok(()); }
            Some("queued" | "running") if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            Some("queued" | "running") => return Err("engine job timed out".into()),
            _ => return Err("invalid engine job state".into()),
        }
    }
}
