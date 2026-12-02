#![cfg(feature = "rmojo")]
use rfastapi_server::rmojobridge::rmojo_handler;
use rfastapi_server::*;

fn app() -> App {
    let src = "def fib(n: int) -> int:\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\ndef spin(n: int) -> int:\n    while True:\n        n = n + 1\n    return n\ndef hi(name):\n    return 'hi ' + name\n";
    App::new(vec![
        Route { method: Method::Get, body: false, path: "/fib/{n}", name: "fib", params: vec![Param::path("n", Kind::Int)], returns: Kind::Int, handler: rmojo_handler(src, "fib", vec![("n", Kind::Int)], Kind::Int, 1_000_000) },
        Route { method: Method::Get, body: false, path: "/spin/{n}", name: "spin", params: vec![Param::path("n", Kind::Int)], returns: Kind::Int, handler: rmojo_handler(src, "spin", vec![("n", Kind::Int)], Kind::Int, 10_000) },
        Route { method: Method::Get, body: false, path: "/hi", name: "hi", params: vec![Param::query("name", Kind::Str)], returns: Kind::Str, handler: rmojo_handler(src, "hi", vec![("name", Kind::Str)], Kind::Str, 1000) },
    ])
    .unwrap()
}

#[test]
fn rmojo_routes() {
    let a = app();
    let r = a.handle("GET", "/fib/20", "", b"");
    assert_eq!((r.status, r.body.as_str()), (200, "6765"));
    let r = a.handle("GET", "/hi", "name=ann", b"");
    assert_eq!((r.status, r.body.as_str()), (200, "\"hi ann\""));
    assert_eq!(a.handle("GET", "/spin/1", "", b"").status, 504);
    assert_eq!(a.handle("GET", "/fib/abc", "", b"").status, 422);
    assert_eq!(a.handle("GET", "/fib/20", "", b"").status, 200); // worker still alive after a 504
}

#[test]
fn rmojo_multi_worker_parallel() {
    use rfastapi_server::rmojobridge::rmojo_handler_n;
    let src = "def fib(n: int) -> int:\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\n";
    let a = std::sync::Arc::new(
        App::new(vec![Route { method: Method::Get, body: false, path: "/fib/{n}", name: "fib", params: vec![Param::path("n", Kind::Int)], returns: Kind::Int, handler: rmojo_handler_n(src, "fib", vec![("n", Kind::Int)], Kind::Int, 100_000_000, 4) }]).unwrap(),
    );
    let hs: Vec<_> = (0..8).map(|_| { let a = a.clone(); std::thread::spawn(move || a.handle("GET", "/fib/22", "", b"")) }).collect();
    for h in hs {
        let r = h.join().unwrap();
        assert_eq!((r.status, r.body.as_str()), (200, "17711"));
    }
}

#[test]
fn rmojo_ir_routes() {
    let ir = r#"{"routes":[{"path":"/sq/{n}","name":"sq","runtime":"rmojo","source":"def sq(n: int) -> int:\n    return n * n\n","params":[{"name":"n","in":"path","type":"int"}],"returns":"int","workers":2}]}"#;
    let a = App::new(rfastapi_server::rmojobridge::routes_from_ir(ir).unwrap()).unwrap();
    assert_eq!(a.handle("GET", "/sq/12", "", b"").body, "144");
    assert!(rfastapi_server::rmojobridge::routes_from_ir(&ir.replace("\"rmojo\"", "\"python\"")).is_err());
}

#[test]
fn rmojo_ir_body_json_and_time_limit() {
    let ir = r#"{"routes":[
 {"path":"/add","name":"add","method":"POST","runtime":"rmojo","source":"def add(a: int, b: int, items) -> int:\n    return a + b + len(items)\n","params":[{"name":"a","in":"body","type":"int"},{"name":"b","in":"body","type":"int"},{"name":"items","in":"body","type":"json"}],"returns":"int","workers":1},
 {"path":"/echo","name":"echo","method":"POST","runtime":"rmojo","source":"def echo(items):\n    return items\n","params":[{"name":"items","in":"body","type":"json"}],"returns":"json","workers":1},
 {"path":"/slow","name":"slow","runtime":"rmojo","source":"def slow() -> int:\n    n = 0\n    while True:\n        n = n + 1\n    return n\n","params":[],"returns":"int","limits":{"steps":100000000000,"ms":150},"workers":1}]}"#;
    let a = App::new(rfastapi_server::rmojobridge::routes_from_ir(ir).unwrap()).unwrap();
    let r = a.handle("POST", "/echo", "", br#"{"items":{"k":[1,2]}}"#);
    assert_eq!((r.status, r.body.as_str()), (200, r#"{"k":[1,2]}"#));
    let r = a.handle("POST", "/add", "", br#"{"a":1,"b":2,"items":[1,2,3]}"#); assert_eq!((r.status, r.body.as_str()), (200, "10")); // list arrives as JSON text "[1,2,3]" (7 chars)
    assert_eq!(a.handle("POST", "/add", "", b"").status, 422);
    let t = std::time::Instant::now();
    assert_eq!(a.handle("GET", "/slow", "", b"").status, 504);
    assert!(t.elapsed().as_millis() < 2000);
    assert!(rfastapi_server::rmojobridge::routes_from_ir(&ir.replace("\"workers\":1}]}", "\"workers\":1,\"limits\":{\"mem_mb\":0}}]}")).is_err()); // mem_mb must be positive
}

#[test]
fn rmojo_ir_mem_limit() {
    let ir = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ir/mem_limit.json")).unwrap();
    let a = App::new(rfastapi_server::rmojobridge::routes_from_ir(&ir).unwrap()).unwrap();
    assert_eq!(a.handle("GET", "/big/1000", "", b"").body, "1000"); // under the cap
    let r = a.handle("GET", "/big/3000000", "", b""); // several tens of MiB -> over 16 MiB
    assert_eq!(r.status, 507, "{}", r.body);
    assert_eq!(a.handle("GET", "/big/1000", "", b"").status, 200); // worker recovers
    assert_eq!(a.handle("GET", "/nolimit/3000000", "", b"").body, "3000000"); // no cap -> allowed
}

#[test]
fn rmojo_mem_budget_caps_workers() {
    use rfastapi_server::rmojobridge::workers_for_mem_budget as f;
    assert_eq!(f(8, Some(16), Some(64)), 4); // 64/16
    assert_eq!(f(2, Some(16), Some(64)), 2); // already below
    assert_eq!(f(8, Some(100), Some(64)), 1); // never below 1
    assert_eq!(f(8, None, Some(64)), 8); // no per-call cap -> unchanged
    assert_eq!(f(8, Some(16), None), 8); // no budget -> unchanged
    assert_eq!(f(100, None, None), 64); // old clamp kept
}
