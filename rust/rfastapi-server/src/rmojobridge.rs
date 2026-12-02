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
    let ps = params.into_iter().map(|(n, k)| (n, if k == Kind::Int { Src::Int } else { Src::Str })).collect();
    rmojo_handler_ex(source, func, ps, returns, false, max_steps, None, workers)
}

/// Where a handler argument comes from. `Body*` read a top-level field of the JSON body; list/dict/other
/// JSON values (RMojo has no list/dict Value type) are passed to the handler as their JSON text (`BodyAny`).
#[derive(Clone, Copy, PartialEq)]
pub enum Src {
    Int,
    Str,
    BodyInt,
    BodyStr,
    BodyAny,
}

/// Full-control builder: per-argument source, `returns_json` (a returned Str is already JSON text and is sent as is),
/// step budget and wall-clock budget `max_ms` (time limit -> 504).
pub fn rmojo_handler_ex(source: &str, func: &str, params: Vec<(&'static str, Src)>, returns: Kind, returns_json: bool, max_steps: u64, max_ms: Option<u64>, workers: usize) -> Handler {
    rmojo_handler_mem(source, func, params, returns, returns_json, max_steps, max_ms, None, workers)
}

/// Like `rmojo_handler_ex` plus `max_mem_mb`: the per-call peak allocation cap (checked after the call; over the cap -> 507).
pub fn rmojo_handler_mem(source: &str, func: &str, params: Vec<(&'static str, Src)>, returns: Kind, returns_json: bool, max_steps: u64, max_ms: Option<u64>, max_mem_mb: Option<u64>, workers: usize) -> Handler {
    let (tx, rx) = channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    let budget = std::env::var("RFASTAPI_RMOJO_MEM_BUDGET_MB").ok().and_then(|v| v.parse().ok());
    for _ in 0..workers_for_mem_budget(workers, max_mem_mb, budget) {
        spawn_worker(source.to_string(), func.to_string(), max_steps, max_ms, max_mem_mb, rx.clone());
    }
    make_handler(tx, params, returns, returns_json)
}

/// Pre-emptive bound on total memory: with a per-call cap `mem_mb` and a route budget `budget_mb`
/// (env `RFASTAPI_RMOJO_MEM_BUDGET_MB`), at most `budget_mb / mem_mb` workers (min 1) run at once, so the worst
/// case is bounded BEFORE any call starts. Without either value the count is only clamped to 1..=64.
pub fn workers_for_mem_budget(workers: usize, mem_mb: Option<u64>, budget_mb: Option<u64>) -> usize {
    let w = workers.clamp(1, 64);
    match (mem_mb, budget_mb) {
        (Some(m), Some(b)) if m > 0 => w.min((b / m).max(1) as usize),
        _ => w,
    }
}

/// Default worker count: available cores, at most 8 (env `RFASTAPI_RMOJO_WORKERS` overrides).
pub fn default_workers() -> usize {
    std::env::var("RFASTAPI_RMOJO_WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8))
}

fn spawn_worker(src: String, f: String, max_steps: u64, max_ms: Option<u64>, max_mem_mb: Option<u64>, rx: Arc<Mutex<Receiver<Job>>>) {
    std::thread::Builder::new()
        .stack_size(1 << 28)
        .spawn(move || {
            let prog: Result<CompiledProgram, String> = rmojo::compile_source(&src);
            let lim = Limits { max_steps, max_ms };
            loop {
                // hold the queue lock only while waiting for a job, never while running it
                let job = match rx.lock() {
                    Ok(g) => g.recv(),
                    Err(_) => break,
                };
                let Ok((args, reply)) = job else { break };
                let base = crate::memcap::begin();
                let mut r = match &prog {
                    Ok(p) => p.call_limited(&f, &args, &lim),
                    Err(e) => Err(e.clone()),
                };
                if let Some(mb) = max_mem_mb {
                    let peak = crate::memcap::peak_since(base);
                    if peak > mb.saturating_mul(1 << 20) {
                        r = Err(format!("MemoryError: call used {} MiB, over limits.mem_mb={mb}", peak >> 20));
                    }
                }
                let _ = reply.send(r);
            }
        })
        .expect("spawn rmojo worker");
}

fn make_handler(tx: Sender<Job>, params: Vec<(&'static str, Src)>, returns: Kind, returns_json: bool) -> Handler {
    let tx = Arc::new(Mutex::new(tx));
    Box::new(move |a: &Args| {
        let field = |n: &str| a.json().and_then(|j| j.get(n));
        let vals: Vec<Value> = params
            .iter()
            .map(|(n, k)| match k {
                Src::Int => Value::Int(a.int(n)),
                Src::Str => Value::Str(a.str(n).to_string()),
                Src::BodyInt => Value::Int(field(n).and_then(|v| v.as_i64()).unwrap_or(0)),
                Src::BodyStr => Value::Str(field(n).and_then(|v| v.as_str()).unwrap_or("").to_string()),
                Src::BodyAny => match field(n) {
                    Some(serde_json::Value::Bool(b)) => Value::Bool(*b),
                    Some(serde_json::Value::Number(x)) if x.is_i64() => Value::Int(x.as_i64().unwrap()),
                    Some(serde_json::Value::Number(x)) => Value::Float(x.as_f64().unwrap_or(0.0)),
                    Some(serde_json::Value::String(s)) => Value::Str(s.clone()),
                    Some(serde_json::Value::Null) | None => Value::Null,
                    Some(o) => Value::Str(o.to_string()), // list / dict -> JSON text
                },
            })
            .collect();
        let (rtx, rrx) = channel();
        if tx.lock().map(|t| t.send((vals, rtx)).is_err()).unwrap_or(true) {
            return Resp::detail(503, "rmojo worker unavailable");
        }
        match rrx.recv() {
            Ok(Ok(Value::Int(i))) if returns == Kind::Int => Resp::json(200, i.to_string()),
            Ok(Ok(Value::Str(s))) if returns == Kind::Str && returns_json => {
                if serde_json::from_str::<serde_json::Value>(&s).is_ok() { Resp::json(200, s) } else { Resp::detail(500, "rmojo handler returned invalid JSON text") }
            }
            Ok(Ok(Value::Str(s))) if returns == Kind::Str => Resp::json(200, serde_json::Value::String(s).to_string()),
            Ok(Ok(_)) => Resp::detail(500, "rmojo handler returned an unexpected type"),
            Ok(Err(e)) if e.starts_with("LimitError") => Resp::detail(504, "handler exceeded its step or time limit"),
            Ok(Err(e)) if e.starts_with("MemoryError") => Resp::detail(507, &e),
            Ok(Err(e)) => Resp::detail(400, &e),
            Err(_) => Resp::detail(503, "rmojo worker unavailable"),
        }
    })
}

/// Build routes from an IR (JSON):
/// `{"routes":[{"path","name","method"?,"runtime":"rmojo","source","func"?,"params":[{"name","in":"path|query","type":"int|str"}],"returns":"int|str","limits":{"steps"?,"ms"?,"mem_mb"?}, body params {"in":"body","type":"int|str|json"}, returns "int|str|json","workers"?}]}`.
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
        let rets = r["returns"].as_str().unwrap_or("int");
        let returns_json = rets == "json";
        let returns = if returns_json { Kind::Str } else { kind(rets)? };
        let method = match r["method"].as_str().unwrap_or("GET") {
            "GET" => Method::Get,
            "POST" => Method::Post,
            "PUT" => Method::Put,
            "PATCH" => Method::Patch,
            "DELETE" => Method::Delete,
            o => return Err(format!("IR: unknown method {o}")),
        };
        let (mut params, mut hp, mut has_body) = (Vec::new(), Vec::new(), false);
        for p in r["params"].as_array().cloned().unwrap_or_default() {
            let n = leak(p["name"].as_str().ok_or("IR: param name missing")?);
            let ty = p["type"].as_str().unwrap_or("int");
            match p["in"].as_str() {
                Some("body") => {
                    has_body = true;
                    hp.push((n, match ty { "int" => Src::BodyInt, "str" => Src::BodyStr, "json" | "any" => Src::BodyAny, o => return Err(format!("IR: unknown body type {o}")) }));
                }
                loc => {
                    let k = kind(ty)?;
                    params.push(if loc == Some("path") { Param::path(n, k) } else { Param::query(n, k) });
                    hp.push((n, if k == Kind::Int { Src::Int } else { Src::Str }));
                }
            }
        }
        let steps = r["limits"]["steps"].as_u64().unwrap_or(50_000_000);
        let mem_mb = match r["limits"].get("mem_mb") {
            None => None,
            Some(m) => Some(m.as_u64().filter(|&x| x > 0).ok_or("IR: limits.mem_mb must be a positive integer")?),
        };
        let ms = r["limits"]["ms"].as_u64();
        let workers = r["workers"].as_u64().map(|w| w as usize).unwrap_or_else(default_workers);
        out.push(Route { method, body: has_body, path, name, params, returns, handler: rmojo_handler_mem(src, func, hp, returns, returns_json, steps, ms, mem_mb, workers) });
    }
    Ok(out)
}
