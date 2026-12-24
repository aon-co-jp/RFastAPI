
<!-- directive-20261125-1130 -->
## 2026-11-25 指示(11:30 まで確認不要) / Directive (no confirmation until 11:30)
**日本語**: 2026-11-25 11:30 まで、未了は確認なしで完成まで自動で進める。需要が少ない・必要性が低いと判断される、あるいは1から大規模に作り直す必要があっても、別の方式で済ませず、正面から作り直す。同時に開発する対象: COBOL_to・Java_to・RFastAPI・2RFastAPI(他の言語・フレームワークから RFastAPI 互換へ。Node.js・TypeScript は例外的に選べ、選ばない選択も可能)・RMojo・RPoRea(RPoem と Reaxt の統合)・2RPoRea(他の言語・フレームワークから RPoRea へ)・Reaxt(React+Next.js+Nuxt.js+Nest.js の統合)。1つ変えたら他を確認し、README・CLAUDE・PORTING・POLICY を日英で同じ日に更新する。
**English**: Until 2026-11-25 11:30, carry unfinished work through to completion automatically without asking. Even if demand looks low or a large from-scratch rewrite is needed, do not substitute another approach; do the real work. Developed together: COBOL_to, Java_to, RFastAPI, 2RFastAPI (converts other languages and frameworks to RFastAPI-compatible code; Node.js and TypeScript are an optional exception and choosing neither is allowed), RMojo, RPoRea (RPoem and Reaxt integrated), 2RPoRea (converts other languages and frameworks to RPoRea) and Reaxt (React + Next.js + Nuxt.js + Nest.js integrated). When one changes, check the others and update README, CLAUDE, PORTING and POLICY in Japanese and English the same day.

<!-- directive-20261125-mojo -->
## 2026-11-25 追記: RFastAPI は Mojo から使えること / Addendum: RFastAPI must be usable from Mojo
**日本語**: RFastAPI は **Mojo から使用できる仕様**を保つ(Python 構文・Rust 実装・Mojo 対応、Windows では RMojo の `compat/wsl-bridge` 経由で WSL 上の Mojo を使う)。2RFastAPI の変換結果も Mojo から使えること。現状: `mojo/` は参照実装で、段階B・Cのサーバーは実験的。Mojo からの呼び出しの実機確認は、確認済みの範囲だけを「確認済み」と書く。11:30 まで確認なしで自動で進める。
**English**: RFastAPI keeps the **specification of being usable from Mojo** (Python syntax, Rust core, Mojo support; on Windows the real Mojo in WSL is driven through RMojo's `compat/wsl-bridge`). Output of 2RFastAPI must be usable from Mojo too. Current state: `mojo/` is a reference implementation and its stage B/C servers are experimental. Only what was actually run is called "verified". Continue automatically without asking until 11:30.

## 2026-11-25 追記: 段階2 rmojo-py と mojo_endpoint(runtime) / Stage 2: rmojo-py and mojo_endpoint(runtime)
**日本語**: `rust/rmojo-py`(PyO3、abi3、拡張名 `rmojo_py`)を追加。Mojo風(Python構文)ソースを RMojo で実行する `Handler(source, max_steps, max_ms)` と `call(name, *args)`(None/bool/int/float/str)。専用の大スタックワーカーでコンパイルは1回、**呼び出し中は GIL を手放す**(300ms の無限ループ中も別 Python スレッドが約28回動いたのを確認)。上限超過は `TimeoutError`、その他は `ValueError`、上限後もワーカーは復帰。`mojo_endpoint(..., runtime=None|"mojo"|"rmojo"|"auto", source=, func=, max_steps=, max_ms=)` を追加:"rmojo" は RMojo 実行、"auto" は公式 Mojo 関数が `ImportError` のとき RMojo へ自動切替、上限超過は HTTP 504、使った実行系は応答ヘッダー `x-rfastapi-runtime`(`mojo`/`rmojo`)。`rmojobridge.rs` は RMojo の `Limits.max_ms` 追加に追従。確認: `tests_rmojo_py.py`(全OK)・`tests/mojo_endpoint/test_rmojo_runtime.py` 5件成功・`cargo test --features rmojo --test rmojo_bridge` 成功。**未確認**: FastAPI 実アプリ越しのヘッダー出力(この PC に fastapi/starlette が無く、導入にはダウンロード許可が要る)、Linux/macOS での rmojo_py ビルド、wheel への同梱、リスト/辞書の値、RSS 上限。ビルドは 64bit Python を `PYO3_PYTHON` で指す(PATH 先頭は32bit)。
**English**: Added `rust/rmojo-py` (PyO3, abi3, module `rmojo_py`): `Handler(source, max_steps, max_ms)` and `call(name, *args)` (None/bool/int/float/str) run Mojo-style (Python-syntax) source in RMojo on one big-stack worker (compiled once) and **release the GIL during a call** (another Python thread ticked about 28 times during a 300 ms spin). Limit overrun raises `TimeoutError`, other errors `ValueError`, and the worker recovers. `mojo_endpoint(..., runtime=None|"mojo"|"rmojo"|"auto", source=, func=, max_steps=, max_ms=)` is new: "rmojo" runs in RMojo; "auto" falls back to RMojo when the official Mojo function raises `ImportError`; limit overrun is HTTP 504; the runtime used is reported in the `x-rfastapi-runtime` response header (`mojo`/`rmojo`). `rmojobridge.rs` follows RMojo's new `Limits.max_ms`. Verified: `tests_rmojo_py.py` (all OK), 5 tests in `tests/mojo_endpoint/test_rmojo_runtime.py`, and `cargo test --features rmojo --test rmojo_bridge`. **Not verified**: the header through a real FastAPI app (no fastapi/starlette on this PC; installing needs download permission), rmojo_py builds on Linux/macOS, shipping it in the wheel, list/dict values, an RSS cap. Build with a 64-bit Python via `PYO3_PYTHON` (the first `python` on PATH is 32-bit).

## 2026-11-26 追記: FastAPI 実アプリ越しの確認 / Verified through a real FastAPI app
**日本語**: 許可を得て fastapi・httpx を導入し(Python 3.13 64bit)、`tests/mojo_endpoint/test_rmojo_fastapi.py` で実 FastAPI アプリ越しに確認した: `/fib/20`=200・6765・ヘッダー `x-rfastapi-runtime: rmojo`、無限ループ=504、不正パス=422、504後も復帰、`/openapi.json` に経路が載る。全6件成功。**未確認**: Linux/macOS での rmojo_py ビルド、wheel 同梱、リスト/辞書の値、RSS 上限。
**English**: With permission, fastapi and httpx were installed (64-bit Python 3.13) and `tests/mojo_endpoint/test_rmojo_fastapi.py` verified it through a real FastAPI app: `/fib/20` returns 200, 6765 and the header `x-rfastapi-runtime: rmojo`; an infinite loop gives 504; a bad path 422; it recovers after a 504; the route appears in `/openapi.json`. All 6 tests pass. **Not verified**: rmojo_py builds on Linux/macOS, wheel packaging, list/dict values, an RSS cap.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RS-JSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RS-JSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 2026-12-01 改名の取りこぼしを反映・試験実測 / Rename leftovers committed, tests measured
**日本語**: mfastapi→rfastapi の置換の取りこぼし(ワークフロー・`rfastapi-core` のパス・ページなど107ファイル)をコミット。WSL(Ubuntu-24.04)で `pip install .`(`rfastapi` 0.2.6、`backend()=rust`)後に `test_autoupdate.py`+`compat/test_tutorial_apps.py` = **8件成功**。**注意**: `tests/` 全体を一括で pytest に渡すと、`rfastapi_equiv_selftest` の `sys.exit(0)` で収集が止まる(既存の癖。個別に実行する)。未了: `test_rust_core.py`(`RFASTAPI_RS_LIB` が要る)の再実行、Mac・iPhone 実機。
**再開用メッセージ**: 前の続きです。`F:\runo\PORTING.md` 末尾を読み、RFastAPI・2RFastAPI・RMojo・pl2pl の未了を確認なしで進めてください。試験は WSL Ubuntu-24.04 の `/root/pt-venv` と `pip install /root/w/RFastAPI`。毎回 README・CLAUDE・PORTING・POLICY を日英で書き、push、VPS を fetch+merge --ff-only。実測してから完了、秘密は書かない、新REST なし、返答は日本語。
**English**: Rename leftovers (workflows, the `rfastapi-core` path, pages; 107 files) are committed. In WSL (Ubuntu-24.04) after `pip install .` (`rfastapi` 0.2.6, `backend()=rust`): `test_autoupdate.py` + `compat/test_tutorial_apps.py` = **8 pass**. **Note**: passing all of `tests/` to pytest at once stops collection at `sys.exit(0)` in `rfastapi_equiv_selftest` (an existing quirk; run files individually). Open: re-run `test_rust_core.py` (needs `RFASTAPI_RS_LIB`), real Mac/iPhone.
**Resume message**: Continuing from before. Read the end of `F:\runo\PORTING.md`, then keep working through the open items of RFastAPI, 2RFastAPI, RMojo and pl2pl without asking. Tests: WSL Ubuntu-24.04, `/root/pt-venv` and `pip install /root/w/RFastAPI`. Every time write README, CLAUDE, PORTING and POLICY in Japanese and English, push, and fast-forward VPS clones. Measure before saying done, never write secrets, no new REST, reply in Japanese.

## 2026-12-02 RMojo橋渡し: 複数ワーカーと IR の runtime:"rmojo" / RMojo bridge: multiple workers and IR runtime:"rmojo"
**日本語**: `rust/rfastapi-server`(機能 `rmojo`)に、(1) 複数ワーカー `rmojo_handler_n(..., workers)`(各ワーカーが1回ずつコンパイル、共有キューから取り出す。既定は `default_workers()`=コア数、最大8、環境変数 `RFASTAPI_RMOJO_WORKERS` で上書き)、(2) IR の `runtime:"rmojo"` ルートを Python 無しで実行する `routes_from_ir` と `rfastapi-server r <port> <ir.json>` を追加した。IR 項目は path/name/method/source/func/params[{name,in,type}]/returns/limits.steps/workers。`runtime` が rmojo 以外ならエラー(黙って別の実行系にしない)。**実測(WSL Ubuntu-24.04)**: `cargo test --features rmojo` で bridge 3件(既存+複数ワーカー8並列+IR)と既定の10件が成功。実HTTP(release、`r` モード)で `/fib/10`=55、`/fib/30` 8並列は workers=1 で1.04秒、workers=4 で0.30秒(約3.5倍)。**未了**: リスト/辞書の値、時間(ms)・RSS 上限、IR の `limits.ms`/`mem_mb`、POST 本文ルート、Python 側 `mojo_endpoint(runtime="rmojo")` の複数ワーカー(GILを手放すので Python スレッドで並列化できるが未測定)、`runtime:"auto"` の IR 対応。
**English**: In `rust/rfastapi-server` (feature `rmojo`): (1) multiple workers via `rmojo_handler_n(..., workers)` (each worker compiles once and pulls from a shared queue; default `default_workers()` = core count, max 8, override with env `RFASTAPI_RMOJO_WORKERS`); (2) `routes_from_ir` and `rfastapi-server r <port> <ir.json>` run IR `runtime:"rmojo"` routes without Python. IR fields: path/name/method/source/func/params[{name,in,type}]/returns/limits.steps/workers. Any runtime other than rmojo is an error (no silent fallback). **Measured (WSL Ubuntu-24.04)**: `cargo test --features rmojo` passes the 3 bridge tests (existing, 8-way parallel multi-worker, IR) and the 10 default tests. Over real HTTP (release, `r` mode): `/fib/10`=55; 8 parallel `/fib/30` took 1.04 s with workers=1 and 0.30 s with workers=4 (about 3.5x). **Open**: list/dict values, time (ms) and RSS limits, IR `limits.ms`/`mem_mb`, POST-body routes, multi-worker use from Python `mojo_endpoint(runtime="rmojo")` (it releases the GIL so Python threads could parallelize it; unmeasured), IR support for `runtime:"auto"`.

- **2026-12-02 依存更新(url 脆弱性・メジャー更新) / Dependency updates (url advisory, majors)**: `converters/cobol_to` の `url` を 2.5.9 へ(RUSTSEC-2026-0592)。`rfd` 0.18(Windows で `cargo check` 成功)、`sha2` 0.11、`sysinfo` 0.40(`System::new()` が `Result` に。失敗時はメモリ0扱いで最小LLM候補)、`ureq` 3(`tls` は `ureq/rustls`、`.set`→`.header`、`.timeout`→`config().timeout_global`、`Error::Status` はステータス確認で再現)。ルートの `cargo test` は全件成功(WSL Ubuntu-24.04)。**未確認**: `cobol_to` のGUIはWSLにwayland開発ライブラリが無くLinuxでは未ビルド、`rfd` 0.18 の実画面での動作は未確認。*Updated `url` to 2.5.9 in cobol_to (RUSTSEC-2026-0592), `rfd` 0.18 (Windows `cargo check` OK), `sha2` 0.11, `sysinfo` 0.40 (`System::new()` now returns `Result`; on failure memory counts as 0, picking the smallest LLM), and `ureq` 3 (`tls` = `ureq/rustls`, new header/timeout API, status errors reproduced by checking the code). Root `cargo test` passes in WSL. Unverified: the cobol_to GUI is not built on Linux (no wayland dev libs in WSL) and `rfd` 0.18 was not exercised on a real screen.*

## 2026-12-02 rfastapi-server (feature rmojo): 時間上限・POST本文・リスト/辞書 / time limit, POST body, list/dict
**日本語**: IR の `limits.ms`(実時間上限、超過は504、実測0.16秒で停止)を実施。POST本文は `params` の `"in":"body"`(`int|str|json`)で最上位フィールドを渡す(本文なしは422)。RMojo の値型にリスト・辞書が無いため、リスト/辞書は **JSON文字列として渡し**、戻り値 `"returns":"json"` はJSON文字列をそのまま返す(不正JSONは500)。`MemoryError` は507。**未了**: `limits.mem_mb` はRMojoに1呼び出しごとのメモリ上限が無く実施できないため、IRに書くと明示エラーで拒否する。リスト/辞書をMojo内でネイティブに扱う処理は未対応。試験: `cargo test --features rmojo` 全成功、実HTTP(curl、`tests/ir/body_limits.json`)で /add=10(200)・/echo(200)・本文なし422・/slow 504 を確認。
**English**: Implemented IR `limits.ms` (wall-clock cap; over the cap returns 504, measured stop at 0.16 s). POST bodies use `"in":"body"` params (`int|str|json`) reading top-level fields (missing body gives 422). RMojo has no list/dict value type, so lists/dicts are **passed as JSON text**, and `"returns":"json"` sends the returned JSON text as is (invalid JSON gives 500). `MemoryError` maps to 507. **Open**: `limits.mem_mb` cannot be enforced (RMojo has no per-call memory cap), so an IR containing it is rejected with a clear error; native list/dict handling inside Mojo is not done. Tests: `cargo test --features rmojo` all pass; real HTTP with curl (`tests/ir/body_limits.json`): /add=10 (200), /echo (200), no body 422, /slow 504.

- **2026-12-02 limits.mem_mb(RMojo経路) / limits.mem_mb for the RMojo path**: **日本語**: IR の `limits.mem_mb` を実施した。RMojo 自体にメモリ上限は無いため、サーバー側の計数アロケーター(`src/memcap.rs`、スレッドごとのカウンタ、機能 `rmojo` のときだけ有効)で1呼び出しのピーク確保量を測り、上限超過は **507**(`MemoryError`、`limits.ms` の504と同じ流儀)で返す。0や数値以外は IR エラー。**限界(未確認ではなく仕様)**: 判定は呼び出しの**後**で、先回りの中断ではない。極端に速く確保し続ける処理は `limits.steps`・`limits.ms`・RMojo 側の MemoryError 上限でしか止まらない。他スレッドで解放された分は数え方がずれうる。実測(WSL Ubuntu-24.04): `cargo test --features rmojo` 全成功(bridge 5件、`tests/ir/mem_limit.json`)、実HTTP(curl)で /big/1000=200、/big/3000000=507(45 MiB 使用、上限16)、再度 /big/1000=200、上限なしの /nolimit/3000000=200。**未確認**: 先回りの強制中断、Windows ネイティブでの実測。 **English**: Implemented IR `limits.mem_mb`. RMojo has no memory cap, so the server counts allocations with a counting global allocator (`src/memcap.rs`, per-thread counters, active only with the `rmojo` feature), measures each call's peak and returns **507** (`MemoryError`, same style as `limits.ms` -> 504) when it is over the cap. Zero or non-numeric values are IR errors. **Limitation (by design)**: the check runs **after** the call, not pre-emptively; a handler that allocates extremely fast is still bounded only by `limits.steps`, `limits.ms` and RMojo's own MemoryError guards, and memory freed on other threads can skew the count. Measured (WSL Ubuntu-24.04): `cargo test --features rmojo` all pass (5 bridge tests, `tests/ir/mem_limit.json`); real HTTP with curl: /big/1000=200, /big/3000000=507 (45 MiB used, cap 16), /big/1000=200 again, uncapped /nolimit/3000000=200. **Unverified**: pre-emptive abort, native Windows measurement.

## 2026-12-02 メモリ上限の先回り(調査と実装) / Pre-emptive memory bound (research and implementation)
**日本語**: 調査結果: 呼び出しの最中に止めるには、(a) アロケーターから panic/null を返す(未定義動作または abort でプロセスごと落ちる)、(b) 監視スレッドで中断(RMojo に中断手段が無い)のいずれも RFastAPI 側だけでは安全にできない。そこで RFastAPI 側だけで可能な範囲として、**ルート単位のメモリ予算**を実装した: 環境変数 `RFASTAPI_RMOJO_MEM_BUDGET_MB` と `limits.mem_mb` から、同時実行ワーカー数を `予算 / mem_mb`(最小1)に制限する(`workers_for_mem_budget`)。最悪ケース(ワーカー数×上限)を呼び出し開始前に抑える。既定(環境変数なし)は従来どおり。テスト `rmojo_mem_budget_caps_workers` 追加、cargo test(rmojo 機能)全件成功。**未確認**: 実サーバーでの環境変数つきの実測、超過してからの 507 自体は従来どおり(呼び出し中の中断ではない)。
**RMojo 側の要望(RMojo は変更していない)**: インタープリターに `max_mem_bytes`(Limits)を足し、割り当て時に `MemoryError` を返してほしい(`max_steps`/`max_ms` と同じ層)。これが入れば 507 を呼び出し中に出せる。
**English**: Findings: stopping mid-call from RFastAPI alone is not safe: returning null/panicking from the allocator is undefined behaviour or aborts the whole process, and a watchdog thread cannot interrupt RMojo (no cancel hook). What RFastAPI can do alone was implemented as a **per-route memory budget**: env `RFASTAPI_RMOJO_MEM_BUDGET_MB` and `limits.mem_mb` cap the concurrent workers at `budget / mem_mb` (min 1) via `workers_for_mem_budget`, bounding the worst case (workers x cap) before any call starts. Default (no env) is unchanged. Test `rmojo_mem_budget_caps_workers` added; the whole cargo test suite with the rmojo feature passes. **Unverified**: a live-server measurement with the env set; the 507 itself is still raised after the call, not mid-call.
**Request to RMojo (RMojo was not changed)**: add `max_mem_bytes` to `Limits` and return `MemoryError` at allocation time (same layer as `max_steps`/`max_ms`); then 507 can fire mid-call.

## 2026-12-05 opentelemetry-api 1.46.0 を除外 / Exclude opentelemetry-api 1.46.0

**日本語**
- 症状: 最新を入れると FastAPI のアプリが全リクエストで 500(`TypeError: get_logger() takes 1 positional argument ...`)。
- 確認(WSL): fastapi 0.165.1 は opentelemetry-api 1.46.0 で失敗し、1.45.0 では 200。
- 対応: 生成する `requirements.txt` と CI の `pip install` に `opentelemetry-api!=1.46.0` を足した。この版だけを除くので、直った後の版はそのまま入る。
- すでに生成したアプリは、この1行を自分で足してください。

**English**
- Symptom: with the latest packages every request to a FastAPI app returned 500 (`TypeError: get_logger() takes 1 positional argument ...`).
- Verified (WSL): fastapi 0.165.1 fails with opentelemetry-api 1.46.0 and returns 200 with 1.45.0.
- Fix: added `opentelemetry-api!=1.46.0` to generated `requirements.txt` files and CI `pip install` lines. Only that release is excluded, so later fixed releases are picked up.
- Apps generated earlier need that line added by hand.

## RFastAPI — acceptance criteria / 判定基準

State the Python and FastAPI versions tested. Track experimental Mojo bindings separately.

検証した Python と FastAPI のバージョンを明記します。実験段階の Mojo バインディングは別に管理します。

## RFastAPI — design review / 設計審査

Validate signed lengths before conversion and keep the input allocation alive throughout the call.

符号付きの長さは型変換前に検証し、呼び出し中は入力領域を保持します。

Use one versionless Cosmo graph with trusted operations or generated ConnectRPC. No REST. Before subgraph or Protobuf deployment, run `wgc subgraph check` in CI. Deprecate fields and verify zero usage before removal.

通信には Cosmo の単一グラフと許可済み操作または生成した ConnectRPC を使い、REST と版別経路は設けません。サブグラフや Protobuf の配備前に CI で `wgc subgraph check` を実行します。項目は非推奨化し、利用ゼロを確認してから削除します。

Prefer safe slices. Document allocation bounds, alignment, initialized length, overlap and ownership before any unsafe access.

安全なスライスを優先し、unsafe 操作の前に確保範囲、整列、初期化済みの長さ、領域の重複、所有権を明記します。

## Open choice / 未決の選択肢

A Python host reuses validation code. A native Rust host reduces language crossings but may require porting validators.

Python ホストは検証コードを再利用できます。Rust ホストは言語間呼び出しが減る一方、検証処理の移植が必要な場合があります。

Keep the current default until the trial in PORTING.md records benefits, costs and a rollback path. / PORTING.md の試行で利点、費用、戻し方を記録するまでは現行の既定値を維持します。

## VersionLessAPI / Versionless API contract

### 日本語
このリポジトリの新しい通信契約に URL や操作名の版番号を追加しません。後方互換な追加を優先し、削除候補は非推奨化して利用状況を確認します。既存の版付き経路・識別子は現在の利用者を壊さず、互換名や移行アダプターを通じて段階的に整理します。ライブラリの SemVer は配布物の互換性を表し、通信契約を版別に分ける理由にはしません。REST は導入せず、対象に応じて許可済み GraphQL 操作、ConnectRPC/gRPC、またはライブラリの型付き API を使います。

### English
Do not add version numbers to new routes or operation names in this repository. Prefer backward-compatible additions and deprecate removal candidates while collecting usage data. Keep existing versioned routes and identifiers working for current consumers; migrate them gradually through compatibility names or adapters. Library SemVer describes package compatibility and does not justify versioning the wire contract. Do not introduce REST; use trusted GraphQL operations, ConnectRPC/gRPC, or typed library APIs as appropriate.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. Tauri compatibility is an optional desktop-shell adapter target, not a server or browser dependency. Do not add REST APIs.

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri 互換は任意のデスクトップシェル用アダプター目標であり、サーバーやブラウザーへの依存にはしません。REST API は追加しません。

## 描画互換の記録

Hyper + Tokio + WASM を主構成としても RHTML / HTML5、RCSS / CSS3、RJavaScript / JavaScript、RTypeScript / TypeScript、RBootStrap / Bootstrap を適用できます。対応範囲は実行可能なテストで確認し、未検証のものは未対応または目標として記録します。REST API は追加しません。
### Rendering compatibility records

Hyper + Tokio + WASM may form the main stack while RHTML / HTML5, RCSS / CSS3, RJavaScript / JavaScript, RTypeScript / TypeScript and RBootStrap / Bootstrap are used as appropriate. Verify support with executable tests. Mark unverified technologies as goals or unverified. Do not add REST APIs.
