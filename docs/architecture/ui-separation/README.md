# UI モデル、描画、検証の境界

基準は v0.9.0 で、コミットは `04461aff828ded00728f8d7a5fede66c3b38b23c`。
Cargo.lock の SHA-256 は `ea65442dff29aec055436f626b5ce2c91ed076d4c4995e3fcbd017a72c67fbd7`。
公開するのは katana-ui-core のみ。Storybook、OS の IME 収集器、kuc-consumer-app は非公開の利用側であり、公開側の通常・ビルド・開発依存に含めない。
[依存方針](../../dependency-policy.md)と[契約と検査](contracts.md)を同時に更新する。

## 変更前の依存

矢印は参照元から参照先へ向く。実線は製品、点線はテストだけの参照。パスは crates/katana-ui-core/src を起点にする。

```mermaid
flowchart LR
  layout <--> interaction
  interaction <--> render_model
  raster_host --> text_raster
  raster_host --> svg_raster
  text_raster -. test & raster-host .-> raster_host
  root[egui 親の合成] --> child[診断一覧アダプタ]
  child --> model[中立モデル]
  child --> ledger[親の AccessKit 記録]
  plan[公開 plan] --> writer[公開 writer]
  writer --> frame[親のフレーム]
  plan --> frame
  story[Storybook] --> plan
```

- 中立層では interaction/action.rs と layout/scroll_area/actions.rs、interaction の矩形・ID と render_model/typed_drag.rs が相互参照する。層内の値型とその操作をセットで扱う。ディレクトリごとに分けると循環する。
- text_raster/mod.rs がテスト時だけ取り込む rasterizer_tests_intrinsic_rtl.rs の逆向きの辺は raster-host も必要。製品からホストの描画・ウィンドウへの依存を認めない。
- egui/text_command_surface/composition の親は診断一覧を配置する。子から親の記録への参照は diagnostics_list の accessibility、adapter の controls/controls_render、header、header/scopes、item_controls、item_row の6ファイル8か所。親の高さだけで groups.rs の実行分岐が変わる。
- storybook-artifacts では consumer_artifact_plan の実行経路がフレームを渡し、保存と再検証の完了後に受領証を発行する。公開 API の出力先へ保存する経路を非公開パッケージに移すと単独配布が成立しない。

## 移行先

```mermaid
flowchart TD
  root[親の配置・操作対象照合] --> child[診断の寸法・入力・描画]
  root --> record[egui のフレーム記録]
  child --> record
  child --> model[表示条件・ID・状態継承]
  root --> model
  exec[plan の進行・転送・登録] --> evidence[フレームと証跡の照合]
  exec --> output[stage の出力と清掃]
  evidence --> output
  output --> writers[同梱 writer]
  story[非公開 Storybook] --> convert[内部の画像変換]
```

1. まず公開 root と子の境界値、操作、イベント、ファイルを固定する。先に名前やパスを移すと未到達の旧行を追えなくなる。
2. モデルには ID と意味上の可視性、子には clip・hover・focus、親には割当と root 固有の照合を残す。記録は root を参照せず、次のフレームに内容を持ち越さない。
3. 保存は読み取り専用の入力から媒体と manifest を生成する。実行順・転送・受領証集合を変更できない。非公開の変換処理は独立に比較し、別プロセスの採用には同等出力、ばらつきを超える短縮、総時間と最大メモリの非悪化を求める。
4. 禁止辺の検査と画面外分岐を一緒に固定し、配布物から独立した利用側で再確認する。検査専用 workspace member は追加しない。

## 依存を再取得する

`python3 scripts/maintenance/cargo_guard.py run -- cargo metadata --locked --no-deps --format-version 1` で publish、dependencies の kind・target と bin の required-features を調べる。
通常依存は同じ入口で `cargo tree -p katana-ui-core --locked -e normal --prefix none --format '{p}'` を実行し、末尾の ` (*)` を除いて起点込みで重複を除く。
default と all-features のほか、表の指定ごとに `--no-default-features --features <指定>` を使う。workspace 同時選択は feature が統合されるため別に測る。

| 指定 | 中立層に加わる主な依存と責務 |
| --- | --- |
| default | serde、serde_json、Unicode の処理。GUI は不要 |
| text-raster | cosmic-text と sha2、Windows では windows-sys |
| svg-raster | resvg と tiny-skia |
| raster-host | 両ラスタと image。egui、eframe、winit 禁止 |
| egui | 両ラスタ、egui、hex、sha2。raster-host 不要 |
| storybook-artifacts | egui、cap-fs-ext、cap-std、image、same-file、tempfile |
| native-ime-evidence | sha2。検証用 bin kuc-native-ime-verify は同梱 |
| egui,native-ime-evidence | UI と IME 検証を併用。保存用 feature は不要 |
| all-features | 上記の和。非公開の収集器と Storybook は含まない |

### 依存の実測

基準 04461aff、aarch64-apple-darwin、Cargo 1.101、Cargo.lock の SHA-256 は
`ea65442dff29aec055436f626b5ce2c91ed076d4c4995e3fcbd017a72c67fbd7`。
metadata は公開 1、非公開 3。上表の順で通常依存の一意なパッケージ数は、起点込みで
14、63、80、111、140、159、24、140、159。ホストや対象OSが変わると条件付きの依存も変わる。
`scripts/ui_boundaries/cargo_boundary_check.py` で機能なしを加えた10構成を再生成する。

### 検査の起点

- 親の配置変更は `python3 scripts/diagnostics_coverage/run_impacted.py --base <比較元>` で旧パスも含めて検出する。
  比較元がない統合検査では親と子の両方を実行する。
- `just ui-separation-contract` は依存の正負例、実ソース、診断の画面外処理、旧テスト出力の回収を検査する。
  通常の製品変更では Linux の test-and-build、リリース前は check の kuc-guardrails-full から呼ぶ。
  文書だけの場合は既存の範囲判定を維持する。
- 配布候補は `python3 scripts/maintenance/cargo_guard.py run -- python3 scripts/ui_consumer/verify.py <版> --package <crate>`、
  公開後の取得確認は同じコマンドの末尾を `--registry` に変更する。独立した workspace の Cargo metadata で版と出所を照合する。

### 検査結果と採否

- [再構築の実測](rebuild.md)と[契約ごとの到達](contracts.md)を分けている。
  初回と5変更条件を交互に各3回実行しても別プロセスによる一貫した再構築時間の短縮は確認できない。
  公開1件、非公開3件を維持し、Storybook 内の変換とファイル管理だけを共通化する。
- `rust_reference_check.py --root <crate> --feature all-features` の診断で、基準の禁止辺は6ファイル8か所。
  変更後の10構成では禁止辺0、未解決のモジュール参照0。
  `--report <出力先>` に構成、製品・テスト、参照元と解決先、製品の循環を残す。
  中立層内などの許可された循環も記録するので、循環の総数を禁止辺として数えない。
  リテラルの include! は参照先をたどる。通常のマクロ呼び出しは展開後の名前まで解決できず、
  モジュール直下の呼び出しを別に列挙する。型の解決と未展開の内容のコンパイルは Rust 側でも検査する。
- 検査の負例は `scripts/ui_boundaries/test_rust_edges.py`、`test_ui_boundaries.py`、
  `scripts/diagnostics_coverage/test_check.py`。検査スクリプトとソースの変更で全量検査の署名も変わる。

[実行結果と一時ファイルの管理](verification.md)に、回帰試験の対象と回収量を記録した。
