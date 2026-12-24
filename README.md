> Latest translations / 翻訳の最新版: [0-LATEST-TRANSLATIONS.md](0-LATEST-TRANSLATIONS.md)

# RFastAPI

## Supported runtimes

RFastAPI is a FastAPI-compatible framework target. It is usable from Python and uses Rust components for routing and input handling. Adapters are being prepared for existing Mojo environments and RMojo, which has Python-like syntax and is implemented in Rust without C++. Mojo itself is an existing runtime and is not developed in this project. Compatibility with each runtime is verified separately.

Mojo integer input now applies the same 1 MiB byte limit as the Rust core. Regression coverage includes inputs at and above the limit.

## Integer and routing compatibility (2026-12-24)

On Windows with Python 3.14.11, FastAPI 0.168.4 and Pydantic 2.14.4, the Rust core now accepts surrounding Unicode whitespace on integers. Internal spaces remain invalid. In `tests/test_rust_core.py`, all 5,263 integer cases agreed with Pydantic under the signed 64-bit limit and all 15,030 query checks agreed with Python. With the Rust extension active, `tests/accel/test_router_equiv.py` matched all 315 requests and seven WebSocket paths per framework for FastAPI and Starlette.

The experimental Modular Mojo 1.3.0 integer parser, RMojo 0.4.5 Rust binding, Rust core and Pydantic 2.14.4 agreed on all 38 cases in `tests/mojo_endpoint/test_integer_parity.py` with the signed 64-bit limit applied. The cases include 19-digit values, overflow, surrounding Unicode whitespace and invalid spaces between digits. Mojo now follows Pydantic's handling of leading zeros and separators in these cases. For example, `0__5` yields `5`, `0_-_8` yields `-8` and `0-05` is rejected.

[User guide, development and security](https://easy-web.tokyo/pl2pl/docs/RFastAPI-catalog.html)


RFastAPI is a FastAPI-compatible Python web framework with performance-critical routing, request parsing, and server components implemented in Rust. It also includes experimental Mojo integrations and a C ABI for native functions.

[日本語版はこちら（Japanese documentation）](README.japan.md)

> **Project status:** The compatibility claims below describe measured coverage, not complete FastAPI compatibility. Features outside the listed test scope remain unsupported or unverified. RFastAPI is not published on PyPI; use the GitHub releases and repository instructions.

## Name and package

The project was renamed from FastAPIM to **RFastAPI** on 2026-11-15. The Python package and import name is `rfastapi`. Native extension modules are named `rfastapi_rust`, `rfastapi_cext`, `rfastapi_native`, and `rfastapi_handlers`; the environment variable prefix is `RFASTAPI_`; C ABI symbols use the `rfastapi_*` prefix. If you previously used `fastapim`, migrate to `rfastapi`. Artifacts for releases through v0.2.0 retain their historical `fastapim-*` filenames.

## Architecture

- **Python API:** Familiar FastAPI-style application definitions and integrations.
- **Rust core:** The default acceleration backend for route matching and selected request parsing. The `rfastapi_rust` PyO3 extension is selected by `rfastapi.backend()` when available; installation can still fall back to the Python implementation when a native build is unavailable.
- **Rust HTTP server:** `rust/rfastapi-server` uses Hyper and Tokio. It supports typed Rust handlers, optional embedded Python handlers, and an optional RMojo execution path.
- **Mojo and C implementations:** `mojo/` and `c/` retain reference and comparison implementations. The C ABI allows Python `ctypes` callers to use native helpers without depending on a particular Python ABI.

The implementation is Python-facing and Rust-centered. C++ is not part of the architecture.

## Install and run tests

The project is not currently published on PyPI. From a checkout, install the Python dependencies and run the test suite:

```bash
python -m pip install fastapi pytest
python -m pytest -q tests
```

The Rust and Mojo components have dedicated scripts under `scripts/`. For example, on WSL with Ubuntu:

```bash
wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/setup-mojo-wsl.sh
wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/build-mojo-wsl.sh
wsl -d Ubuntu -- bash /mnt/f/RFastAPI/scripts/test-rust-server-wsl.sh
```

Use the scripts from PowerShell when they are Windows-facing; Git Bash may rewrite `/mnt/...` paths. Mojo is a nightly toolchain and its syntax can change, so check the setup script and current CI configuration for the tested version.

## Compatibility and verification

RFastAPI checks compatibility by comparing behavior with real FastAPI and Starlette implementations. The CI compatibility workflow runs on pushes and pull requests and covers the configured Python versions.

Measured coverage includes:

- `rfastapi.ir_to_openapi_skeleton(ir)` and `rfastapi.diff_openapi(openapi, skeleton)`: compatibility diff against the real `/openapi.json` (`openapi` version, `info` (title/version), paths, methods, `operationId`, parameters, body presence, tags, success status).
- Starlette-style route matching, path parameters, method errors, redirects, and WebSocket routing in the documented test scope.
- Integer and query-string parsing compared with Pydantic and `urllib.parse.parse_qsl`.
- FastAPI-compatible validation responses (422) and OpenAPI output for the implemented server routes.
- Differential fuzzing of route matching against Starlette.
- Python wheels and Rust server binaries built by CI for the platforms listed in the release workflow.

Some recorded measurements are specific to WSL Ubuntu and the listed dependency versions. They should not be treated as universal performance guarantees. In one benchmark, the compiled extension's `RouteTable` improved route-table lookup for larger tables; the `ctypes` call overhead can make small or early-hit searches slower.

### Compatibility limits

RFastAPI is not a drop-in implementation of every FastAPI, Starlette, or Pydantic feature. In particular, the README's measured server coverage does not claim full support for dependency injection (`Depends`), arbitrary Pydantic request-body models, middleware, every Starlette converter, or all HTTP behaviors. See `README.japan.md` and the tests for the detailed scope and known differences.

The Rust server supports GET, HEAD, POST, PUT, PATCH, and DELETE, JSON request bodies, OpenAPI output, and the documented error behavior. Its RMojo integration supports IR routes with the `rmojo` runtime, worker limits, execution-time limits, and memory accounting. Memory limits are checked after a call; they do not forcibly interrupt allocation mid-call. Lists and dictionaries in that path are represented as JSON text rather than native Mojo collection values.

## Native platforms

Platform status differs between the Python framework, native helper library, and Mojo runtime:

| Platform | Status |
| --- | --- |
| Linux x86-64 | C and Mojo native helpers tested; Python and Rust server workflows are available in CI. |
| Windows 10/11 | C ABI DLL builds tested for x64 and x86; Mojo use is through WSL. Rust server builds are provided by CI. |
| Android | C ABI libraries built for arm64-v8a, armeabi-v7a, x86_64, and x86; execution on a device or emulator is unverified. |
| macOS | Build approach is documented, but not verified on a Mac in the recorded environment. |
| iOS | Static-library integration is a design target; Xcode and real-device verification are unavailable. |
| FreeBSD and other Unix systems | C build is expected to be portable, but remains unverified. |
| TV platforms | Not verified. |

Native helper support does not mean that the complete FastAPI Python stack runs on Android or iOS. Python 2 is end-of-life; only the shared native helper layer has historical Python 2.7 checks. FastAPI, Pydantic, and Starlette require Python 3.

## Mojo integration

RFastAPI includes several levels of Mojo integration:

- A Mojo extension module with a `RouteTable` for Python 3.
- A C ABI implementation for native helpers, with Mojo and C implementations.
- `mojo_endpoint` for exposing selected Mojo functions through a FastAPI application.
- Experimental Mojo-owned HTTP server stages, retained as reference implementations; the Rust server is the primary server for distribution and new features.
- An optional `rmojo` runtime in the Rust server for routes described by an IR document.

See the scripts and examples in `mojo/`, `examples/`, `tests/mojo/`, and `tests/ir/` for the supported paths and their verification.

## API and transport policy

The project policy is to avoid designing or implementing REST APIs. For application APIs, prefer **Connect** with JSON for browser and command-line clients, and **gRPC** for service-to-service traffic or streaming requirements. GraphQL is reserved for read-only queries where clients need selected fields. HTTP endpoints required by external standards—such as OAuth callbacks, webhooks, health checks, static files, or telemetry—may remain ordinary HTTP interfaces.

The project follows a versionless API policy: evolve the single API surface compatibly and deprecate fields before removal. Do not introduce versioned endpoints such as `/v1` or `/v2`.

## Releases and downloads

Download available packages and binaries from:

<https://github.com/aon-co-jp/RFastAPI/releases/latest>

The Rust server is distributed as standalone CI-built binaries for the supported x64 and ARM64 Linux, Windows, and macOS targets. RFastAPI itself is distributed as Python wheels rather than a Windows installer. PyPI publication and real-device verification on Android, iOS, BSD, and TV platforms remain open items.

## Project links

- Design: [`DESIGN.md`](DESIGN.md)
- FastAPI documentation: <https://fastapi.tiangolo.com/>
- FastAPI source: <https://github.com/fastapi/fastapi>
- Releases: <https://github.com/aon-co-jp/RFastAPI/releases>

## Compatibility check

Run `python -m pytest -q tests` in the configured Python environment. Compare validation errors as well as successful responses.

[PORTING.md](PORTING.md) · [POLICY.md](POLICY.md) · [AGENTS.md](AGENTS.md)

## Design proposal

Use one Python-compatible host for a validation module. Compare Python and Mojo callers at `rfastapi_path_matches`, including non-ASCII paths.

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice

A Python host reuses validation code. A native Rust host reduces language crossings but may require porting validators.

**Trial proposal** — Choose one host per listener after comparing error compatibility and p95 latency on identical requests.

## VPS · aruaru-db

VPS の通常運用では aruaru-db だけを使います。MongoDB は接続確認用に設定済みで、通常は停止しています。二重書き込みは無効です。

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and stays stopped during normal operation. Dual writes are disabled.

## Versionless API policy

Evolve each public API surface compatibly without adding versioned routes such as /v1. Add optional fields and operations, keep existing fields and behavior, and deprecate before removal. Remove a deprecated contract only after usage data confirms it is unused and a migration path is documented. Keep package release versions separate from wire-contract versions. Preserve existing versioned identifiers as compatibility aliases during staged migrations. Use trusted GraphQL operations through open-cosmo or generated ConnectRPC/gRPC where this repository participates in service communication. Do not introduce REST handlers or clients. See POLICY.md and PORTING.md.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. Tauri compatibility is an optional desktop-shell adapter target, not a server or browser dependency. Do not add REST APIs.

## How RFastAPI connects Python, Mojo and RMojo

| Path | What runs | When to use it |
| --- | --- | --- |
| Python → RFastAPI → Rust | The Python package defines application behavior. The optional PyO3 extension accelerates routing and selected parsing operations. | Keep Python libraries and inspect the active backend with `rfastapi.backend()`. A Python fallback is possible. |
| Python → official Mojo | `mojo_endpoint` wraps a compiled callable with a Python signature so the framework can inspect the arguments. | Move a measured compute bottleneck into a compiled extension. The wrapper holds the GIL during this call. Isolate long tasks in another worker. |
| Rust server → RMojo | With the `rmojo` feature, the server runs supported Mojo-style handlers from its intermediate representation in the Rust interpreter. Each worker prepares the program once. | Use this route when the handler can run without CPython. Test the supported syntax and the execution budget separately from the official Mojo compiler. |

The server's `python` feature embeds Python through PyO3. The `rmojo` feature depends on the sibling RMojo checkout. The server manifest also expects open-cpu alongside RFastAPI. In the RMojo bridge, lists and dictionaries cross as JSON text. Memory accounting occurs after a call and cannot stop an allocation in progress.

From a Python environment with RFastAPI installed, inspect the backend without starting a server.

```python
import rfastapi
print(rfastapi.backend())
```

For byte-level work, Python can load RMojo-Memory via ctypes and official Mojo can use OwnedDLHandle. RMojo has its own built-in rmem module. Exchange bytes or values across separate stores. Handle numbers are valid only within the store that allocated them. A successful Python import does not verify either Mojo execution path.

[python/rfastapi/mojo.py](https://github.com/aon-co-jp/RFastAPI/blob/main/python/rfastapi/mojo.py) · [rust/rfastapi-server/Cargo.toml](https://github.com/aon-co-jp/RFastAPI/blob/main/rust/rfastapi-server/Cargo.toml) · [rust/rfastapi-server/src/rmojobridge.rs](https://github.com/aon-co-jp/RFastAPI/blob/main/rust/rfastapi-server/src/rmojobridge.rs)

## 2026-12-20 · Dependency maintenance

The Rust server now requires `serde_json` `1.0.157` or later for RustSec 2026-0649, 0650 and 0659. A daily GitHub Actions check inspects `rust/rfastapi-server/Cargo.lock`. Only a newer 1.0 patch that changes the version and checksum alone may be published after a successful build, tests and independent lock reconstruction. Other changes and conflicting history require review.

Use **Actions → Verify serde_json patches → Run workflow** to run the same check. Manual runs on main can push qualifying updates.

Place `open-cpu` and `RMojo` alongside this checkout and run `cargo test --locked --manifest-path rust/rfastapi-server/Cargo.toml`.

## Rendering and compatibility digest (2026-12-24)

Hyper + Tokio + WASM may form the main stack while HTML5 / RHTML, CSS3 / RCSS, JavaScript / RJavaScript, TypeScript / RTypeScript and Bootstrap / RBootStrap are used as appropriate. Record browser-delivered formats, conversion and build paths, and verified scope separately. Claims of support must cite runtime tests. Mark unverified technologies as goals or unverified.
