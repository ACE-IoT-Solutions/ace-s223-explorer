//! Native adapter for verifying imported source graphs against the published CDL tools.
use cdl_model::Document;
use std::collections::BTreeMap;
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("core") {
        println!("{}", serde_json::to_string(&s223_g36::core()).unwrap());
        return Ok(());
    }
    let path = args
        .get(2)
        .ok_or("g36-tools core | verify <document.json> | run <document.json> <request.json>")?;
    let mut document: Document =
        serde_json::from_str(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let core = s223_g36::core();
    for (id, class) in &core.classes {
        document.library.classes.insert(id.clone(), class.clone());
    }
    for (id, e) in &core.enumerations {
        document.library.enumerations.insert(id.clone(), e.clone());
    }
    let cxf = cxf::to_json(&document).map_err(|e| format!("{e:?}"))?;
    let reread = cxf::from_json(&cxf, &core).map_err(|e| format!("{e:?}"))?;
    let execution = s223_g36::execution_document(&reread)?;
    if args[1] == "execution" {
        println!("{}", serde_json::to_string_pretty(&execution).unwrap());
        return Ok(());
    }
    let registry = cdl_blocks::Registry::new(execution.library.clone());
    let program = cdl_exec::Program::compile(&execution, &registry).map_err(|e| e.to_string())?;
    if args[1] == "verify" {
        println!(
            "{}",
            serde_json::json!({"status":"pass","classes":document.library.classes.len(),"instances":document.instances().unwrap().len(),"cxfRoundTrip":true})
        );
        return Ok(());
    }
    let request: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(args.get(3).ok_or("missing request")?)
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut state = program.instantiate();
    let mut samples = Vec::new();
    for frame in request["frames"].as_array().ok_or("frames array")? {
        for (name, value) in frame["inputs"].as_object().ok_or("inputs object")? {
            let scalar = if let Some(v) = value.as_bool() {
                cdl_exec::Scalar::Boolean(v)
            } else if let Some(v) = value.as_i64() {
                cdl_exec::Scalar::Integer(v)
            } else {
                cdl_exec::Scalar::Real(value.as_f64().ok_or("scalar")?)
            };
            let h = program.input(name).map_err(|e| e.to_string())?;
            let scalar = match (h.data_type(), scalar) {
                (cdl_model::DataType::Real, cdl_exec::Scalar::Integer(v)) => {
                    cdl_exec::Scalar::Real(v as f64)
                }
                (_, v) => v,
            };
            state.set(&h, scalar).map_err(|e| e.to_string())?;
        }
        state
            .step(frame["dt"].as_f64().unwrap_or(1.))
            .map_err(|e| e.to_string())?;
        if frame["record"].as_bool() == Some(false) {
            continue;
        }
        let mut out = BTreeMap::new();
        if let Some(t) = frame.get("time") {
            out.insert("timeSeconds", t.clone());
        }
        for name in request["outputs"].as_array().ok_or("outputs array")? {
            let name = name.as_str().ok_or("output string")?;
            let h = program
                .output(name)
                .or_else(|_| {
                    program.trace(&s223_g36::execution_trace(
                        &execution,
                        &format!("{}.{}", document.root.name, name),
                    ))
                })
                .map_err(|e| e.to_string())?;
            let value = match state.get(&h).map_err(|e| e.to_string())? {
                cdl_exec::Scalar::Real(v) => serde_json::json!(v),
                cdl_exec::Scalar::Integer(v) => serde_json::json!(v),
                cdl_exec::Scalar::Boolean(v) => serde_json::json!(v),
            };
            out.insert(name, value);
        }
        samples.push(out);
    }
    println!("{}", serde_json::to_string(&samples).unwrap());
    Ok(())
}
