# PORTING

## 2026-11-16 配布の仕上げ / Distribution finish
**日本語**: Windows 32bit wheel は配布済みと確認(古い「未了」を訂正)。Rust サーバー(`rust/rfastapi-server`)の単体バイナリを Linux/Windows/macOS の x64・ARM64 で CI ビルドし、起動して応答を確かめてから Release へ添付する(`.github/workflows/wheels.yml` の `server` ジョブ、v0.2.2〜)。**追記(2026-11-16)**: Rust サーバーが GET/HEAD/POST/PUT/PATCH/DELETE と JSON 本文に対応(`Route.method`/`Route.body`、`Args::json()`)。本文なしは422 `missing`、不正JSONは422 `json_invalid`、パスは合うがメソッド違いは405+`Allow`、本文1MB超は413、OpenAPI にメソッド別・`requestBody` を出力。CIのスモークにPOST/405/422を追加。 **決定(2026-11-16)**: 純Mojo版サーバー(ステージB/C)は廃止しない。通常の配布・機能追加はRust版(`rust/rfastapi-server`)を正とし、純Mojo版は「正しいMojoとして動くか」の確認テストが必要になったときに使う基準実装として残す(Mojo用CIも維持)。 **未了**: PyPI 公開(所有者のアカウントが必要)、Android/iOS/BSD/TV の実機。
**English**: Win32 wheels are confirmed shipped (the stale "not yet" was corrected). The standalone Rust server (`rust/rfastapi-server`) is CI-built for Linux/Windows/macOS on x64 and ARM64, smoke-tested (it starts and answers) and attached to the Release (`server` job in `.github/workflows/wheels.yml`, from v0.2.2). **Update (2026-11-16)**: the Rust server now handles GET/HEAD/POST/PUT/PATCH/DELETE and JSON bodies (`Route.method`/`Route.body`, `Args::json()`). A missing body gives 422 `missing`, invalid JSON 422 `json_invalid`, a path match with the wrong method 405 + `Allow`, bodies over 1 MB 413; OpenAPI lists per-method operations and `requestBody`. The CI smoke test now covers POST/405/422. **Decision (2026-11-16)**: the pure-Mojo server (stages B/C) is NOT retired. The Rust server (`rust/rfastapi-server`) is the primary one for distribution and new features; the pure-Mojo server stays as the reference implementation to use whenever a check as genuine Mojo is needed (the Mojo CI is kept). **Open**: PyPI publication (needs the owner's account), real Android/iOS/BSD/TV devices.

## 2026-11-17 到達点 / Status
**日本語**: v0.2.3 公開済み(win_arm64/win32を含むwheelとサーバーバイナリ)。未了: PyPI公開(所有者の認証が必要)、`rust/rfastapi-server/Cargo.lock`の未コミット差分。
**English**: v0.2.3 is released (wheels incl. win_arm64/win32 and server binaries). Open: PyPI (owner credentials), uncommitted `rust/rfastapi-server/Cargo.lock` diff.

## open-cpu の同梱と、アクセラレーターの扱い(2026-11-17)
- **同梱済み(実行時に AVX-512BW > AVX2 > NEON > スカラーを自動選択、`OPEN_CPU_MAX_ISA`で上限指定可)**: RFastAPI(`--cpu`、長いクエリ文字列の探索)、RMojo(`rmojo cpu`、`str.find`/`str.count`)、open-web-server・open-easy-web(起動時の要約、`System/GetCpu`、FastCGIヘッダー走査)。実機はNEONをSnapdragon端末2台で、AVX-512BWはCIで確認(開発PCはAVX2まで)。
- **2FastAPI**: 変換ツール(Python)で、実行時の計算処理を持たないため open-cpu は使わない。
- **open-cuda / aruaru-llm / open-directx は同梱しない**: 共有基盤を1回だけVPSに入れ、各サイトはConnect/gRPCで呼ぶ方針(本ファイル冒頭の配備アーキテクチャ方針)に従う。
- **ブラウザ(Windows/Linux/Mac/Android/iPhone)**: 計算はサーバー側で行うため、どの端末のブラウザからでも利用できる。RMojoのWASM(`wasm32-unknown-unknown`の`cargo check`は通過)は将来の遊び場候補。WASMでは open-cpu のSIMD自動選択は使わない。
- **スマホのアクセラレーター化**: `open-cpu/remote`(`open-cpu-remote`)。実測では手元PCが速いため自動判断は「手元のみ」で、手元が非力な場合に効く。詳細は`open-cpu/remote/README.md`。

## 起動時の自動バージョンアップ(2026-11-17)/ Self-update at startup
**日本語**: 起動のたびに前回の確認から24時間以上たっていれば、切り離した子プロセスで GitHub の最新リリースを調べ、新しければ取得して入れ替える(起動は遅くならない。更新は次回の起動から有効で、その旨を一度だけ表示)。**リリースの `<ファイル名>.sha256` と一致したときだけ**入れ替え、`.sha256` が無いリリース・GitHub 以外の取得先・先行版(-alpha 等)へは更新しない。信頼の根拠は GitHub への TLS と SHA-256(電子署名ではない)。手動実行と停止は下表。失敗は黙って次回に回し、理由は状態ディレクトリの `last_error` に残る。
**English**: On each start, if 24 h have passed since the last check, a detached child process queries the latest GitHub release and, if newer, downloads and swaps it in (startup is not delayed; the update takes effect on the next start, announced once). It installs **only if the SHA-256 matches the release's `<file>.sha256`**; releases without `.sha256`, non-GitHub hosts and pre-releases are refused. Trust = TLS to GitHub + SHA-256 (not a signature). Failures are silent and recorded in `last_error` in the state directory.
- RFastAPI: Python パッケージは `accelerate()` 呼び出し時に起動し、`pip download --no-index`(PyPI は見ない)で環境に合うホイールを取得→SHA-256 検証→`pip install --no-deps`。`rfastapi-server` バイナリは単体で自己入れ替え(Windows は実行中 exe を `.old` へ退避)。手動: `python -m rfastapi._autoupdate --now` / `rfastapi-server update`、停止: `RFASTAPI_NO_UPDATE=1`。状態: `~/.rfastapi/`。

## 上流の新版への追従(2026-11-17)/ Following upstream releases
- **定期試験**: CI を毎日(UTC 03:23)実行し、最新の Python・Flask・Django・FastAPI・Starlette(RMojo は最新の CPython との差分試験)で再試験。失敗したら日付つきの issue を1件起こす。
- **easy-web.tokyo**: `runo/scripts/refresh_versions.py` を VPS のタイマー(`easy-web-intros-refresh.timer`、1時間ごと)で実行し、RFastAPI・RMojo・2FastAPI・2FastAPI-VSC の最新版と上流(Python・Flask・Django・FastAPI・Starlette・Rust・Mojo)の最新版を各紹介ページと `/demo` に表示(`<製品>/versions.json`)。ページはダウンロード専用のまま。
- **未了**: 上流の新版が出たときに、利用者の環境(Flask/Django 等)まで自動で上げる機能は無い(本製品が更新するのは本製品自身)。aruaru-llm の同梱は未着手(open-cpu は同梱済み)。iPhone・iPad には対応していない。

## Android(aarch64)向けサーバーと自己更新(2026-11-17)/ Android server and self-update
**日本語**: v0.2.6 で `rfastapi-server-android-aarch64`(+`.sha256`)をReleaseへ添付。Android 14 実機(arm64)で、起動・`GET /fib/10`=55・`POST /echo`・`PUT`=405を確認し、版を0.0.1に偽装したビルドが `rfastapi-server update` で実リリース v0.2.6 を取得→SHA-256検証→置換→次回起動で通知まで通った。ビルドは `cargo ndk -t arm64-v8a`(`MSYS_NO_PATHCONV` をビルド時に設定しない。adb時だけ要る)。**未了**: PyPI公開(後回し)、iOS/BSD/TV実機。
**English**: v0.2.6 attaches `rfastapi-server-android-aarch64` (+`.sha256`). On a real Android 14 arm64 phone it starts, answers `GET /fib/10`=55, `POST /echo` and 405 for `PUT`; a build disguised as 0.0.1 ran `rfastapi-server update`, fetched the real v0.2.6, verified SHA-256, replaced itself and announced it on the next start. Build with `cargo ndk -t arm64-v8a` (do not set `MSYS_NO_PATHCONV` while building; only adb needs it). **Open**: PyPI publication (postponed), iOS/BSD/TV devices.

## API 方針: REST 全廃・gRPC / Connect へ (2026-11-04)

### 日本語
- **REST は全廃する。新しい API は REST で作らない。** ブラウザや `curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`、本文は JSON)、サービス間は **gRPC / gRPC-web**(RPoem の管理API `open_runo.admin.v1.Admin` と同じ流儀)。ストリーミングは、必要になってから。
- **既存の REST は、触るときに順に移す。** 移したら旧 REST の経路は消す。移行が終わるまで残るが、**新規には追加しない**。
- **JSON は RS-JSON に統一**する(読み込みは `from_str_secure` / `parse_secure` でサイズ・深さ・重複キーの上限つき、書き出しは `rust_json::fast`)。ブラウザの WASM に `prost` は入れない(サイズが増えるため)。
- **例外(自分たちの API ではなく、相手の規格が決めているもの)**: ACME、OAuth/OIDC のコールバック、第三者(GitHub など)からの Webhook、ヘルスチェック、静的ファイル配信、OTLP など。これらは規格どおりの HTTP を受ける。
- 参考実装: `RPoem`(`open_runo.admin.v1.Admin`)、`open-easy-web`(`server/src/connect.rs`、`proto/open_easy_web/admin/v1/admin.proto`)。
- ※ このリポジトリのコードが既に方針どおりかどうかは、各リポジトリの現状による。この節は方針の記録であり、コードの変更を意味しない。

### English
- **REST is being abolished. New APIs are not built as REST.** APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`, JSON body); service-to-service calls use **gRPC / gRPC-web** (the same style as RPoem's admin API `open_runo.admin.v1.Admin`). Streaming only when it is actually needed.
- **Existing REST endpoints are migrated one by one, when they are touched.** The old REST route is removed once migrated. Until migration is finished they remain, but **no new ones are added**.
- **JSON is unified on RS-JSON**: reading with `from_str_secure` / `parse_secure` (size, depth and duplicate-key limits), writing with `rust_json::fast`. `prost` is not put into browser WASM (it would grow the binary).
- **Exceptions (shapes dictated by someone else's standard, not our own API)**: ACME, OAuth/OIDC callbacks, webhooks from third parties (e.g. GitHub), health checks, static file serving, OTLP, and so on. These accept plain HTTP as the standard requires.
- Reference implementations: `RPoem` (`open_runo.admin.v1.Admin`) and `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Note: whether the code in a given repository already follows this policy depends on that repository. This section records the policy; it does not mean the code has been changed.

### Deutsch (KI-Übersetzung, redaktionell überarbeitet; noch nicht von Muttersprachlern geprüft)
- **REST wird vollständig abgeschafft; neue APIs entstehen nicht mehr als REST.** APIs, die aus dem Browser oder per `curl` aufgerufen werden, verwenden **unäre Connect-Aufrufe** (`POST /<Paket>.<Service>/<Methode>`, `content-type: application/json`, JSON-Body). Zwischen Diensten kommen **gRPC bzw. gRPC-web** zum Einsatz, im selben Stil wie die Admin-API von RPoem (`open_runo.admin.v1.Admin`). Streaming wird erst ergänzt, wenn es tatsächlich gebraucht wird.
- **Bestehende REST-Endpunkte werden schrittweise umgestellt, und zwar immer dann, wenn man ohnehin an ihnen arbeitet.** Sobald ein Endpunkt umgestellt ist, wird die alte REST-Route entfernt. Bis zum Abschluss der Migration bleiben die übrigen bestehen, es werden aber **keine neuen mehr hinzugefügt**.
- **JSON wird einheitlich über RS-JSON verarbeitet**: Gelesen wird mit `from_str_secure` bzw. `parse_secure` (mit Obergrenzen für Größe, Verschachtelungstiefe und doppelte Schlüssel), geschrieben mit `rust_json::fast`. `prost` wird nicht in das Browser-WASM aufgenommen, da es die Datei vergrößern würde.
- **Ausnahmen (Schnittstellen, deren Form ein fremder Standard vorgibt und die nicht zu unserer eigenen API gehören)**: ACME, OAuth/OIDC-Callbacks, Webhooks von Drittanbietern (z. B. GitHub), Health-Checks, die Auslieferung statischer Dateien, OTLP und Ähnliches. Diese nehmen, wie vom jeweiligen Standard verlangt, gewöhnliches HTTP entgegen.
- Referenzimplementierungen: `RPoem` (`open_runo.admin.v1.Admin`) und `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Hinweis: Ob der Code eines einzelnen Repositorys diese Richtlinie bereits erfüllt, hängt vom jeweiligen Repository ab. Dieser Abschnitt dokumentiert lediglich die Richtlinie; er besagt nicht, dass der Code schon angepasst wurde.

### Русский (перевод выполнен с помощью ИИ и отредактирован; носителями языка пока не проверен)
- **От REST мы полностью отказываемся; новые API больше не создаются в стиле REST.** API, к которым обращаются из браузера или через `curl`, используют **унарные вызовы Connect** (`POST /<пакет>.<Service>/<Method>`, `content-type: application/json`, тело запроса — JSON). Для взаимодействия между сервисами применяются **gRPC и gRPC-web** — в том же стиле, что и административный API RPoem (`open_runo.admin.v1.Admin`). Потоковая передача данных добавляется лишь тогда, когда в ней действительно возникает необходимость.
- **Существующие REST-эндпоинты переводятся поэтапно — по мере того, как с ними приходится работать.** После перевода старый REST-маршрут удаляется. Пока миграция не завершена, оставшиеся эндпоинты сохраняются, но **новые не добавляются**.
- **Работа с JSON унифицирована на основе RS-JSON**: чтение — через `from_str_secure` или `parse_secure` (с ограничениями на размер, глубину вложенности и повторяющиеся ключи), запись — через `rust_json::fast`. `prost` в браузерный WASM не включается, поскольку это увеличило бы размер файла.
- **Исключения (интерфейсы, форму которых определяет чужой стандарт, а не наш собственный API)**: ACME, обратные вызовы OAuth/OIDC, вебхуки сторонних сервисов (например, GitHub), проверки работоспособности, раздача статических файлов, OTLP и тому подобное. Такие интерфейсы принимают обычный HTTP, как того требует соответствующий стандарт.
- Эталонные реализации: `RPoem` (`open_runo.admin.v1.Admin`) и `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Примечание: соответствует ли код конкретного репозитория этой политике, зависит от самого репозитория. Данный раздел лишь фиксирует политику и не означает, что код уже изменён.

## API 方針の補足: 用語の整理と使い分け (2026-11-04)

### 日本語
**1つに統一するものではなく、別の層の話です。** 「REST の代わり」になるのは Connect・gRPC・GraphQL だけで、WASM は画面を作る技術です。

| 用語 | 何か | REST の代わりか |
|---|---|---|
| REST | URL と HTTP メソッドで操作を表す API の作り方 | 全廃する側 |
| **Connect** | `POST /サービス名/メソッド名` に JSON を送る形式。`curl` でもブラウザの `fetch` でも呼べる | はい(**採用**) |
| **gRPC** | 同じ「サービス/メソッド」の考え方を、バイナリ(protobuf)と HTTP/2 で行う形式。速く、ストリーミングも得意 | はい(**サービス同士に採用**) |
| gRPC-web | gRPC のブラウザ向けの変形版 | はい(必要なら) |
| GraphQL | 欲しい項目を問い合わせる形式 | 一部だけ(**問い合わせ(読み取り)専用**) |
| WASM | Rust をブラウザの中で動かす仕組み | いいえ(画面を作る技術) |

- **ブラウザの画面や `curl` から呼ぶ API は Connect**(POST、JSON を RS-JSON で読み書き)。ブラウザの WASM は素の gRPC を話せず、Connect なら `fetch` のままで、`prost` を足さずに済む(画面のサイズも増えない)。
- **サービス同士の通信(サーバー間、重い処理、ストリーミング)は gRPC。** 多くは Connect で足りるので、ストリーミングが必要になった所だけ gRPC に上げる。
- **GraphQL は、まとめて問い合わせたいときの読み取り専用。** 書き込み(操作)には使わない。
- **WASM は画面を作る技術として、そのまま使う。** 画面から呼ぶ API が Connect になっただけ。
- 外部の規格が形を決めるもの(ACME、OAuth のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)は、規格どおりの HTTP のまま。
- **迷ったら Connect。**

### English
**These are not alternatives to unify; they sit at different layers.** Only Connect, gRPC and GraphQL can replace REST; WASM is a way to build the UI.

| Term | What it is | Replaces REST? |
|---|---|---|
| REST | API style that expresses operations through URLs and HTTP methods | The thing being abolished |
| **Connect** | `POST /Service/Method` with a JSON body; callable from `curl` and from a browser `fetch` | Yes (**adopted**) |
| **gRPC** | The same service/method idea over binary (protobuf) and HTTP/2; fast, good at streaming | Yes (**for service-to-service**) |
| gRPC-web | A browser-friendly variant of gRPC | Yes (if needed) |
| GraphQL | A query language: ask for exactly the fields you want | Partly (**read-only queries**) |
| WASM | Runs Rust inside the browser | No (a UI technology) |

- **APIs called from browser screens or `curl` use Connect** (POST, JSON read and written with RS-JSON). Browser WASM cannot speak plain gRPC; with Connect it stays a `fetch`, and `prost` is not needed (the binary does not grow).
- **Service-to-service calls (server to server, heavy work, streaming) use gRPC.** Connect is enough in most places; move a call to gRPC only where streaming is actually needed.
- **GraphQL is read-only**, for queries that gather several pieces of data. It is not used for writes (operations).
- **WASM stays as the way to build the UI.** The API it calls simply became Connect.
- Interfaces whose shape an outside standard dictates (ACME, OAuth callbacks, third-party webhooks, health checks, static files, OTLP) stay plain HTTP.
- **When in doubt, use Connect.**

### Deutsch (KI-Übersetzung, sprachlich überarbeitet; noch nicht von Muttersprachlern geprüft)
**Es geht nicht darum, eine einzige Technik auszuwählen – die Begriffe liegen auf unterschiedlichen Ebenen.** Als Ersatz für REST kommen nur Connect, gRPC und GraphQL in Frage; WASM dagegen ist eine Technik, mit der die Benutzeroberfläche gebaut wird.

| Begriff | Was ist das? | Ersatz für REST? |
|---|---|---|
| REST | Ein API-Stil, bei dem Operationen über URLs und HTTP-Methoden ausgedrückt werden | wird abgeschafft |
| **Connect** | `POST /Dienst/Methode` mit JSON im Body; aufrufbar mit `curl` ebenso wie mit `fetch` im Browser | ja (**gewählt**) |
| **gRPC** | Dasselbe Prinzip aus Dienst und Methode, aber über binäres protobuf und HTTP/2; schnell und gut für Streaming geeignet | ja (**zwischen Diensten**) |
| gRPC-web | Eine für den Browser angepasste Variante von gRPC | ja (bei Bedarf) |
| GraphQL | Abfragesprache, mit der man genau die benötigten Felder anfordert | teilweise (**nur für lesende Abfragen**) |
| WASM | Führt Rust-Code direkt im Browser aus | nein (Technik für die Oberfläche) |

- **APIs, die von Browseroberflächen oder per `curl` aufgerufen werden, verwenden Connect** (POST; JSON wird mit RS-JSON gelesen und geschrieben). WASM im Browser kann kein reines gRPC sprechen. Mit Connect bleibt es bei einem gewöhnlichen `fetch`, und `prost` ist nicht nötig – die WASM-Datei wird dadurch nicht größer.
- **Für die Kommunikation zwischen Diensten (Server zu Server, rechenintensive Aufgaben, Streaming) wird gRPC eingesetzt.** In den meisten Fällen reicht Connect aus; auf gRPC wird nur dort umgestellt, wo Streaming tatsächlich gebraucht wird.
- **GraphQL dient ausschließlich lesenden Abfragen**, wenn mehrere Informationen gebündelt abgefragt werden sollen. Für Schreibzugriffe (Operationen) wird es nicht verwendet.
- **WASM bleibt die Technik für die Oberfläche.** Geändert hat sich lediglich, dass die aufgerufene API nun auf Connect beruht.
- Schnittstellen, deren Form durch einen externen Standard festgelegt ist (ACME, OAuth-Callbacks, Webhooks von Drittanbietern, Health-Checks, statische Dateien, OTLP), bleiben gewöhnliches HTTP.
- **Im Zweifel: Connect.**

### Русский (перевод выполнен с помощью ИИ и литературно отредактирован; носителями языка пока не проверен)
**Это не варианты, из которых нужно выбрать один, а технологии разных уровней.** Заменить REST могут только Connect, gRPC и GraphQL; WASM же — это способ создания пользовательского интерфейса.

| Термин | Что это | Заменяет REST? |
|---|---|---|
| REST | Стиль построения API, при котором операции выражаются через URL и HTTP-методы | отменяется |
| **Connect** | `POST /Сервис/Метод` с телом в формате JSON; вызывается как из `curl`, так и из браузерного `fetch` | да (**выбран**) |
| **gRPC** | Тот же принцип «сервис — метод», но поверх двоичного формата protobuf и HTTP/2; работает быстро и хорошо подходит для потоковой передачи | да (**для связи между сервисами**) |
| gRPC-web | Адаптированный для браузера вариант gRPC | да (при необходимости) |
| GraphQL | Язык запросов: клиент запрашивает ровно те поля, которые ему нужны | частично (**только запросы на чтение**) |
| WASM | Позволяет выполнять код на Rust прямо в браузере | нет (технология для интерфейса) |

- **API, которые вызываются из браузерных интерфейсов или через `curl`, строятся на Connect** (POST; JSON читается и записывается через RS-JSON). Браузерный WASM не умеет работать с «чистым» gRPC. С Connect достаточно обычного `fetch`, а `prost` не требуется — размер WASM-файла не увеличивается.
- **Для обмена между сервисами (сервер — сервер, ресурсоёмкие задачи, потоковая передача) применяется gRPC.** В большинстве случаев достаточно Connect; на gRPC переходят только там, где потоковая передача действительно необходима.
- **GraphQL используется только для чтения**, когда нужно получить сразу несколько связанных данных. Для записи (операций) он не применяется.
- **WASM по-прежнему остаётся технологией для интерфейса.** Изменилось лишь то, что вызываемый им API теперь построен на Connect.
- Интерфейсы, форма которых задана внешним стандартом (ACME, обратные вызовы OAuth, вебхуки сторонних сервисов, проверки работоспособности, статические файлы, OTLP), остаются обычным HTTP.
- **Если есть сомнения — выбирайте Connect.**

## 補足: ストリーミングの対応状況 (2026-11-07)

### 日本語
- **server-streaming は対応済み**(`RPoem` の `open-runo-connect-*`、RPoem main `1570371`・`34cb595`)。Connect は `application/connect+json` のエンベロープ、gRPC / gRPC-web でも受ける。途中エラーは終端フレームで返し、件数・時間の上限、切断時の資源解放、実 TCP での `WatchEvents` 試験を通過。**VPS には未反映**。
- **使いどころ**: 変更の監視、進捗の逐次通知、長い生成の逐次返却など、サーバーから複数回返したい所。1回で済む呼び出しは従来どおり Connect の単純呼び出し。client-streaming / 双方向は、必要になってから。
- 独語・露語は未追記(日英のみ)。

### English
- **Server-streaming is supported** (`open-runo-connect-*` in RPoem, main `1570371` / `34cb595`): `application/connect+json` envelopes, also via gRPC / gRPC-web; mid-stream errors end with a terminal frame; item/time limits, resource release on disconnect, and a real-TCP `WatchEvents` test pass. **Not yet deployed to the VPS.**
- **When to use**: watching changes, progress updates, incremental results. One-shot calls stay plain Connect unary. Client-streaming / bidirectional only when needed.
- German and Russian not yet added.

## 2026-11-23 追記: 手元でのテストの動かし方(日本語)
- Rust コアは `cd rust/rfastapi-core && cargo build --release` で作ります(DLL は `target/release/deps/rfastapi_core.dll`)。環境変数 `RFASTAPI_RS_LIB` にそのパスを、`PYTHONPATH` に `python` フォルダーを指定します。
- **落とし穴**: この PC の既定の `python` は32ビット版で、64ビットの DLL を読めません(`WinError 193`)。64ビット版(`C:\Users\noruk\AppData\Local\Python\pythoncore-3.14-64\python.exe`)を使い、`pytest`・`pydantic`・`httpx`・`starlette`・`fastapi` を入れてください。
- 結果: `tests/test_rust_core.py`(スクリプト形式、整数5158件・クエリ15030件で差0)、`tests/compat` と `tests/test_autoupdate.py` の8件が成功しました。`tests/accel` と Mojo 系は未実施です。

## 2026-11-23 追記: Mojo/RMojo 対応設計
[`DESIGN-MOJO.md`](DESIGN-MOJO.md) に、公式 Mojo と RMojo の2系統でハンドラを持つ設計(契約 `rfastapi.handler.v1`、`rmojo-core` 化、入口A/B、自動フォールバック、検証計画、段階0〜6)を書いた。段階0の実測: RMojo は無限ループ・メモリ増加に上限が無く(5秒タイムアウトまで継続)、再帰のみ上限あり。実装は未着手。

## 2026-11-23 追記: RMojo ハンドラ橋渡し(段階1〜2) / RMojo handler bridge
**日本語**: `rust/rfastapi-server` に機能 `rmojo`(`src/rmojobridge.rs`)を追加。`rmojo_handler(source, func, params, returns, max_steps)` が、Mojo風ソースの関数を RMojo(`F:\RMojo`、`call_limited`)で実行する。専用ワーカースレッド(大きなスタック、コンパイルは1回)、ループ上限超過は504、ハンドラのエラーは400、ワーカー不在は503。`tests/rmojo_bridge.rs` で `/fib/20`=6765・文字列・無限ループ504・不正パス422・504後の復帰を確認。既定機能の試験10件も成功。**未了**: 複数ワーカー(今は直列)、IRの `runtime:"rmojo"` 指定、リスト/辞書の値、時間・メモリ上限、Pythonの `mojo_endpoint` 経由、実HTTP越しの負荷測定。
**English**: Added the `rmojo` feature to `rust/rfastapi-server` (`src/rmojobridge.rs`): `rmojo_handler(...)` runs a function of Mojo-style source in RMojo (`call_limited`) on one dedicated big-stack worker (compiled once). Step-limit overrun gives 504, handler errors 400, missing worker 503. `tests/rmojo_bridge.rs` verifies `/fib/20`=6765, strings, infinite loop 504, bad path 422 and recovery after a 504; the 10 default-feature tests still pass. **Open**: multiple workers (serial today), `runtime:"rmojo"` in the IR, list/dict values, time/memory limits, the Python `mojo_endpoint` path, and real-HTTP load measurements.

## 2026-11-23 追記: RMojo 段階1の完了確認
**日本語**: RMojo が lib 化(`compile_source`/`CompiledProgram::call`)とループのステップ上限(`call_limited`)を済ませた(`778cea2`・`52ba2c6`、`cargo test` 13件成功)。次は段階2(`rmojo-py` と `mojo_endpoint(runtime="rmojo")`)。未了: 時間・メモリ上限。
**English**: RMojo now has the lib split and the loop step limit (13 tests pass). Next: stage 2 (`rmojo-py`, `runtime="rmojo"`). Open: time and memory limits.

## 2026-11-24 追記: RMojo のメモリ上限
**日本語**: RMojo にリスト/文字列/range の要素数上限(2,000万、`MemoryError`)が入った。段階0の「メモリ上限」は要素数で一部解消、RSS 上限は未了。次は段階2(`rmojo-py`)。
**English**: RMojo now caps list/string/range size at 20M elements (`MemoryError`). Stage 0's memory item is partly covered (RSS cap open). Next: stage 2 (`rmojo-py`).

## 2026-11-25 現況・未了 / Status and open items

### 日本語

現状: FastAPI 互換で、中身に Rust のコアを持つ Python 用の枠組み。最近は CI が姉妹の RMojo を取得するようにして互換試験(compat)を通し、RMojo のメモリ上限を文書に追記した。この PC では Rust コアが未ビルドのため、確認は純 Python の範囲にとどまる。残り: Mac・iPhone の実機での確認(ここには実機がありません)。翻訳: AI 翻訳(ja/en 以外)、ネイティブの確認はまだです。

### English

Status: a FastAPI-compatible Python framework with a Rust core. Recently CI was made to fetch the sibling RMojo so the compat tests pass, and the RMojo memory limit was documented. On this PC the Rust core is not built, so local checks cover only the pure-Python part. Open: checks on a real Mac and iPhone (no such devices here). Translations: AI-translated (other than ja/en), not yet checked by native speakers.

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

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 2026-11-27 Rustコアをビルドして全試験を実測 / Rust core built, all tests measured
**日本語**: これまで「この PC では Rust コア未ビルド」だった点を解消。WSL(Ubuntu-24.04)で `pip install .`(`rfastapi.backend()`=`rust`)と `rust/rfastapi-core` の `cargo build --release` を行い、`RFASTAPI_RS_LIB` を指定して実行: `test_rust_core.py`=整数5,158件・クエリ15,030件で Pydantic/`parse_qsl` との差0、`accel/test_router_equiv.py`=Starlette/FastAPI と経路一致、`test_autoupdate.py`=5件成功、`compat/test_tutorial_apps.py`=3件成功。注意: `test_rust_core.py` には pydantic が要る。残り: Mac・iPhone 実機。
**English**: The "Rust core not built on this PC" gap is closed. In WSL (Ubuntu-24.04), `pip install .` (`rfastapi.backend()` = `rust`) and `cargo build --release` of `rust/rfastapi-core`, then with `RFASTAPI_RS_LIB` set: `test_rust_core.py` 5,158 int and 15,030 query cases with 0 differences from Pydantic/`parse_qsl`; `accel/test_router_equiv.py` routes equal to Starlette/FastAPI; `test_autoupdate.py` 5 pass; `compat/test_tutorial_apps.py` 3 pass. Note: `test_rust_core.py` needs pydantic. Open: real Mac/iPhone.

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

## RFastAPI — migration checklist / 移行時の確認

Run `python -m pytest -q tests` in the configured Python environment. Compare validation errors as well as successful responses.

設定済みの Python 環境で `python -m pytest -q tests` を実行し、正常応答と検証エラーを比較します。

Record the revision, environment, expected and actual results. / 対象コミット、環境、期待値、実測値を記録します。

## RFastAPI — proposed migration trial / 移行試験案

Use one Python-compatible host for a validation module. Compare Python and Mojo callers at `rfastapi_path_matches`, including non-ASCII paths.

Validate signed lengths before conversion and keep the input allocation alive throughout the call.

検証モジュールには Python 互換のホストを1つ使います。`rfastapi_path_matches` で非 ASCII パスを含めて Python と Mojo の呼び出し結果を比較します。

符号付きの長さは型変換前に検証し、呼び出し中は入力領域を保持します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

A Python host reuses validation code. A native Rust host reduces language crossings but may require porting validators.

Python ホストは検証コードを再利用できます。Rust ホストは言語間呼び出しが減る一方、検証処理の移植が必要な場合があります。

**Trial proposal / 試行案**

Choose one host per listener after comparing error compatibility and p95 latency on identical requests.

同一リクエストでエラー互換性と応答時間の95パーセンタイルを比較し、待ち受け先ごとにホストを1つ選びます。

Record the baseline, identical input, observed difference and reversal condition. / 基準構成、共通入力、実測差、元に戻す条件を記録します。

## VersionLessAPI migration / 移行手順

### 日本語
1. 変更対象と現行利用者を調査し、追加項目の互換性を検査します。
2. 任意フィールド・別名・新しい操作を先に追加し、既存の呼び出しを保ちます。
3. テストとスキーマ互換性検査を実施し、非推奨項目の利用状況を計測します。
4. 利用ゼロと移行手順を確認した後に限り、削除を別変更として提案します。

### English
1. Identify affected contracts and consumers, then check compatibility for proposed additions.
2. Add optional fields, aliases or operations first while preserving existing callers.
3. Run tests and schema compatibility checks, and measure use of deprecated contracts.
4. Propose removal separately, only after confirming zero usage and a documented migration path.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. Tauri compatibility is an optional desktop-shell adapter target, not a server or browser dependency. Do not add REST APIs.

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri 互換は任意のデスクトップシェル用アダプター目標であり、サーバーやブラウザーへの依存にはしません。REST API は追加しません。

## 2026-12-20　依存更新の自動化

Rust サーバーの `serde_json` の下限を `1.0.157` に変更し、RustSec の 2026-0649、0650、0659 に対応しました。毎日 GitHub Actions で `rust/rfastapi-server/Cargo.lock` を確認します。自動反映は同じ 1.0 系で版とチェックサムだけが変わり、ビルド・テスト・再照合に成功した場合に限ります。ほかの差分や履歴の競合は手動確認に回します。

GitHub の **Actions → Verify serde_json patches → Run workflow** からも実行できます。main での手動実行は条件を満たせば push します。

ローカルでは親ディレクトリに `open-cpu` と `RMojo` を用意し、`cargo test --locked --manifest-path rust/rfastapi-server/Cargo.toml` を実行します。

## 2026-12-20 · Dependency maintenance

The Rust server now requires `serde_json` `1.0.157` or later for RustSec 2026-0649, 0650 and 0659. A daily GitHub Actions check inspects `rust/rfastapi-server/Cargo.lock`. Only a newer 1.0 patch that changes the version and checksum alone may be published after a successful build, tests and independent lock reconstruction. Other changes and conflicting history require review.

Use **Actions → Verify serde_json patches → Run workflow** to run the same check. Manual runs on main can push qualifying updates.

Place `open-cpu` and `RMojo` alongside this checkout and run `cargo test --locked --manifest-path rust/rfastapi-server/Cargo.toml`.

## 描画互換の記録

Hyper + Tokio + WASM を主構成としても RHTML / HTML5、RCSS / CSS3、RJavaScript / JavaScript、RTypeScript / TypeScript、RBootStrap / Bootstrap を適用できます。対応範囲は実行可能なテストで確認し、未検証のものは未対応または目標として記録します。REST API は追加しません。
### Rendering compatibility records

Hyper + Tokio + WASM may form the main stack while RHTML / HTML5, RCSS / CSS3, RJavaScript / JavaScript, RTypeScript / TypeScript and RBootStrap / Bootstrap are used as appropriate. Verify support with executable tests. Mark unverified technologies as goals or unverified. Do not add REST APIs.
