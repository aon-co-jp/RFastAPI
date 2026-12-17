# RFastAPI — Codex / ChatGPT

## Working in RFastAPI

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

Run `python -m pytest -q tests` in the configured Python environment. Compare validation errors as well as successful responses.

State the Python and FastAPI versions tested. Track experimental Mojo bindings separately.

設定済みの Python 環境で `python -m pytest -q tests` を実行し、正常応答と検証エラーを比較します。

検証した Python と FastAPI のバージョンを明記します。実験段階の Mojo バインディングは別に管理します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.

## RFastAPI — proposal review / 設計案の確認

Validate signed lengths before conversion and keep the input allocation alive throughout the call.

符号付きの長さは型変換前に検証し、呼び出し中は入力領域を保持します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Choose one host per listener after comparing error compatibility and p95 latency on identical requests.

同一リクエストでエラー互換性と応答時間の95パーセンタイルを比較し、待ち受け先ごとにホストを1つ選びます。
