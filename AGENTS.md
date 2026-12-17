# RFastAPI — Codex / ChatGPT

## Working in RFastAPI

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

Run `python -m pytest -q tests` in the configured Python environment. Compare validation errors as well as successful responses.

State the Python and FastAPI versions tested. Track experimental Mojo bindings separately.

設定済みの Python 環境で `python -m pytest -q tests` を実行し、正常応答と検証エラーを比較します。

検証した Python と FastAPI のバージョンを明記します。実験段階の Mojo バインディングは別に管理します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.
