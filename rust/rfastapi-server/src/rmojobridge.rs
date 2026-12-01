//! RMojo bridge: handlers written in Mojo-style source run in the memory-safe RMojo interpreter (no Python, no GIL).
//! A pool of worker threads (large stack, program compiled once per worker) executes calls from a shared queue;
//! each call has a loop-step budget.
use crate::{Args, Handler, Kind, Resp};
use rmojo::{CompiledProgram, Limits, Value};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

type Job = (Vec<Value>, Sender<Result<Value, String>>);

/// Build a handler that calls `func` of `source` with `params` (name, kind) taken from the request (one worker).
/// Returns int/str as JSON. Errors: step limit -> 504, other handler errors -> 400 (detail), worker gone -> 503.
pub fn rmojo_handler(source: &str, func: &str, params: Vec<(&'static str, Kind)>, returns: Kind, max_steps: u64) -> Handler {
    rmojo_handler_n(source, func, params, returns, max_steps, 1)
}

/// Same as `rmojo_handler` but with `workers` threads pulling jobs from a shared queue, so slow calls
/// no longer queue behind one another. `workers` is clamped to 1..=64.
pub fn rmojo_handler_n(source: &str, func: &str, params: Vec<(&'static str, Kind)>, returns: Kind, max_steps: u64, workers: usize) -> Handler {
    let (tx, rx) = channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..workers.clamp(1, 64) {
        spawn_worker(source.to_string(), func.to_string(), max_steps, rx.clone());
    }
    make_handler(tx, params, returns)
}

/// Default worker count: available cores, at most 8 (env `RFASTAPI_RMOJO_WORKERS` overrides).
pub fn default_workers() -> usize {
    std::env::var("RFASTAPI_RMOJO_WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8))
}

fn spawn_worker(src: String, f: String, max_steps: u64, rx: Arc<Mutex<Receiver<Job>>>) {
    std::thread::Builder::new()
        .stack_size(1 << 28)
        .spawn(move || {
            let prog: Result<CompiledProgram, String> = rmojo::compile_source(&src);
            let lim = Limits { max_steps, max_ms: None };
            loop {
                // hold the queue lock only while waiting for a job, never while running it
                let job = match rx.lock() {
                    Ok(g) => g.recv(),
                    Err(_) => break,
                };
                let Ok((args, reply)) = job else { break };
                let r = match &prog {
                    Ok(p) => p.call_limited(&f, &args, &lim),
                    Err(e) => Err(e.clone()),
                };
                let _ = reply.send(r);
            }
        })
        .expect("spawn rmojo worker");
}

fn make_handler(tx: Sender<Job>, params: Vec<(&'static str, Kind)>, returns: Kind) -> Handler {
    let tx = Arc::new(Mutex::new(tx));
    Box::new(move |a: &Args| {
        let vals: Vec<Value> = params
            .iter()
            .map(|(n, k)| match k {
                Kind::Int => Value::Int(a.int(n)),
                Kind::Str => Value::Str(a.str(n).to_string()),
            })
            .collect();
        let (rtx, rrx) = channel();
        if tx.lock().map(|t| t.send((vals, rtx)).is_err()).unwrap_or(true) {
            return Resp::detail(503, "rmojo worker unavailable");
        }
        match rrx.recv() {
            Ok(Ok(Value::Int(i))) if returns == Kind::Int => Resp::json(200, i.to_string()),
            Ok(Ok(Value::Str(s))) if returns == Kind::Str => Resp::json(200, serde_json::Value::String(s).to_string()),
            Ok(Ok(_)) => Resp::detail(500, "rmojo handler returned an unexpected type"),
            Ok(Err(e)) if e.starts_with("LimitError") => Resp::detail(504, "handler exceeded its step limit"),
            Ok(Err(e)) => Resp::detail(400, &e),
            Err(_) => Resp::detail(503, "rmojo worker unavailable"),
        }
    })
}

/// Build routes from an IR (JSON):
/// `{"routes":[{"path","name","method"?,"runtime":"rmojo","source","func"?,"params":[{"name","in":"path|query","type":"int|str"}],"returns":"int|str","limits":{"steps"?},"workers"?}]}`.
/// Only `runtime:"rmojo"` is accepted here; anything else is an error (no silent fallback).
pub fn routes_from_ir(ir: &str) -> Result<Vec<crate::Route>, String> {
    use crate::{Method, Param, Route};
    let v: serde_json::Value = serde_json::from_str(ir).map_err(|e| format!("IR: {e}"))?;
    let leak = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    let kind = |s: &str| match s {
        "int" => Ok(Kind::Int),
        "str" => Ok(Kind::Str),
        o => Err(format!("IR: unknown type {o}")),
    };
    let mut out = Vec::new();
    for r in v["routes"].as_array().ok_or("IR: routes missing")? {
        let rt = r["runtime"].as_str().unwrap_or("rmojo");
        if rt != "rmojo" {
            return Err(format!("IR: runtime {rt:?} is not supported by this server (only \"rmojo\")"));
        }
        let path = leak(r["path"].as_str().ok_or("IR: path missing")?);
        let name = leak(r["name"].as_str().unwrap_or(path));
        let src = r["source"].as_str().ok_or("IR: source missing")?;
        let func = r["func"].as_str().unwrap_or(name);
        let returns = kind(r["returns"].as_str().unwrap_or("int"))?;
        let method = match r["method"].as_str().unwrap_or("GET") {
            "GET" => Method::Get,
            "POST" => Method::Post,
            "PUT" => Method::Put,
            "PATCH" => Method::Patch,
            "DELETE" => Method::Delete,
            o => return Err(format!("IR: unknown method {o}")),
        };
        let (mut params, mut hp) = (Vec::new(), Vec::new());
        for p in r["params"].as_array().cloned().unwrap_or_default() {
            let n = leak(p["name"].as_str().ok_or("IR: param name missing")?);
            let k = kind(p["type"].as_str().unwrap_or("int"))?;
            params.push(if p["in"].as_str() == Some("path") { Param::path(n, k) } else { Param::query(n, k) });
            hp.push((n, k));
        }
        let steps = r["limits"]["steps"].as_u64().unwrap_or(50_000_000);
        let workers = r["workers"].as_u64().map(|w| w as usize).unwrap_or_else(default_workers);
        out.push(Route { method, body: false, path, name, params, returns, handler: rmojo_handler_n(src, func, hp, returns, steps, workers) });
    }
    Ok(out)
}
