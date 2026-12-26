# UI boundary checks

`rtk proxy just ui-separation-contract` が依存と参照の正負例、実ソースと関連する回帰を実行する。

## Cargo 境界

```sh
rtk proxy python3 scripts/ui_boundaries/cargo_boundary_check.py --run-cargo "$PWD" --trees-dir tmp/verification/ui-separation-251/boundaries
```

この入口は metadata と既定と機能なしを含む全10構成の `cargo tree -e normal` を自動生成し、各 Cargo 実行を `scripts/maintenance/cargo_guard.py run --` 経由にする。既存スナップショットを検査する場合は `--metadata` と `--trees-dir` を使う。欠落スナップショットは合格にしない。

## Rust 参照境界

```sh
rtk proxy python3 scripts/ui_boundaries_runner.py
```

`requirements.txt` の `tree-sitter` と `tree-sitter-rust` を一時venvへ導入して使う。解析器は Rust 構文木から `mod`、inline mod、`#[path]`、`cfg/cfg_attr` を解決し、`use` の入れ子・別名・再公開と crate/self/super の型・式参照を追う。診断は製品/試験、feature、ファイル、行、元シンボル、解決先、理由を出す。循環経路も出力し、未解決参照は strict 合格にしない。

移行前の v0.9.0（04461aff）では、診断一覧から親の AccessKit 記録へ6ファイル8件の逆参照があった。共通の記録に移行後は10構成で禁止参照・未解決参照がともに0件。RTL 試験の `raster_host` 参照は test かつ raster-host が有効な場合に限って許可する。

同じ実行中に限り、完全に同じバイト列の構文木を共有し、各構成で cfg と参照を再評価する。`tmp/verification/rust-edges.log` に辺と循環経路、展開していないマクロ呼び出しを記録する。展開結果の依存をこの検査だけでは判定できない。

`test_ui_boundaries.py` と `test_rust_edges.py` で、空入力、別名、未解決モジュール、別公開対象、GUI ランタイム混入、構成切替と同じパスの入力変更を検査する。
