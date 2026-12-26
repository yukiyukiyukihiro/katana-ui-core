# 公開契約と検査の対応

基準は [依存図](README.md) の v0.9.0。試験名は crates/katana-ui-core/tests のバイナリまたは配下のテスト。型の実体・再公開パス・既存の構造体リテラルを同時に使う。試験が 0 件なら未検証とする。

| 入力、公開口 | 成功時 / 拒否時の観測 | feature、検査、担当 |
| --- | --- | --- |
| molecule の DiagnosticsList、DiagnosticsListOptions、DiagnosticLocation | 同名別キーと改名を区別。隠れた選択の保持と実行拒否 | default、diagnostics_list_contract、diagnostics_retained_controls_contract、モデル |
| egui::diagnostics_list の EguiDiagnosticsListAdapter | 有効な操作は 1 イベント。無効・失効は 0。描画と操作領域、AccessKit の矩形は個別に照合 | egui、egui_diagnostics_list_adapter_contract、子 |
| egui::text_command_surface の EguiTextCommandSurfacePresentation と root | 更新ごとに残る scope と group のみ継承。取り外し・別 root では初期化 | egui、egui_diagnostics_retention_contract の updates、親 |
| 同モジュールの投影 token | 版なしと 1、未知版・空対象・不正 payload の拒否、revision と identity | egui、egui_host_root_facade_contract、egui_text_command_root_contract、親 |
| ConsumerArtifactPlanIssuer、V1、V2、GenericInteractionClass | V1 は 10 操作、V2 は可変長。空・重複・異なる root・不正 effect・overflow・port 不足を拒否 | storybook-artifacts、egui_consumer_artifact_plan_public_contract と lib の consumer_artifact_plan、発行側 |
| execute_next、execute_next_with_clipboard_port、execute_next_with_evidence_error | 操作後に ScopeSelected の 1 件と選択ノードを観測してから転送。Unicode の型付き失敗を維持 | storybook-artifacts、egui_diagnostics_retention_contract の artifact、execution_frame |
| ConsumerArtifactEvidence、consume_forwarding_receipt_once | stage・leaf・revision・ハッシュに結合。別 plan・再消費は拒否。nonce をまたいで比較しない | storybook-artifacts、同 artifact と lib の receipt、実行側 |
| 公開 writer と保存形式 | PNG 再復号、媒体 manifest、Unicode JSON、consumer manifest の順に確定。V2 でも kuc.consumer-full-editor-artifact.v1 | storybook-artifacts、artifact と lib の support、保存側 |
| ラスタ、ネイティブ入力 | 文字計測、SVG、共有境界、IME の検証と収集を区別 | text_raster_long_text_contract、svg_raster_adapter_contract、raster_host_grid_shared_border_contract、just native-ime-contract |

## 親子の境界

グループ有無 G と scope 有無 S に対し、見出し高 H は 30 + 28 × (1 + G + S)、希望高 P は H + 136。残り R を最低 1 とし、親は子があれば min(P, R − 1) を割り当てる。子の内部では viewport の最小高が 1 なので、親が H 以下しか割り当てない場合も内部の高さと外側の clip を区別する。通常行 34 と見出し 28 の組で 3 個目は 124 から始まる。123、124、125 はそれぞれ画面外、接触、1 単位露出。一括行は 136 と 170 が境界。親の変更時も子の非交差と一括行のスキップを両方通す。

## 失敗時の状態

| 時点 | 次の操作 | 残すもの |
| --- | --- | --- |
| 4 種のいずれかと衝突 | ExistingMedia、別の出力先で再試行可能 | 既存バイト、段数、未転送の入力 |
| 準備後の操作・転送・保存の失敗 | 再試行は StageExecutionFailed。再転送も発行も禁止 | 前段と無関係なファイル。対象段の清掃失敗は Artifact |
| 成功 | 発行集合に記録し 1 段だけ進める | 4 ファイル。受領証は 1 回だけ消費可能 |

## 再構築候補と比較条件

| 変更 | 再コンパイル・再リンクの候補 | 同じ条件で通す検査 |
| --- | --- | --- |
| モデル | 公開 lib と利用側 | 状態・絞り込み・イベントと親子 |
| 親の高さ | egui 有効の lib と利用側 | レイアウト、子、公開 root、画面外の到達 |
| 公開 plan | storybook-artifacts 有効の lib と利用側 | 2 段、拒否、保存、受領証 |
| Storybook 変換 | 非公開側 | 復号画素、順序、遅延、失敗時の出力 |
| 結合テストだけ | 当該テストバイナリ | 対象件数と実行結果 |

実測は Cargo の compiler-artifact.fresh と timings で確認する。初回と再利用を分け、比較入力、lock、機能、フォント、ジョブ数をそろえる。局所 LCOV と全量の 100% 判定は別に記録する。

## 分離後の検査記録

基準は 04461aff。比較手順は同じツールと lock を使い、作業中の入力を
`scripts/diagnostics_coverage/scope.py` の SHA-256 で固定する。
採取前後で異なった場合は記録を受け付けない。
基準のテスト名は記録機能のモジュール移動だけを正規化し、候補の実行名と多重集合で照合する。

| 責務 | 移動先と検査対象 | 測定結果 |
| --- | --- | --- |
| 表示条件、状態継承 | molecule/structured/diagnostics_list/projection.rs。旧 mod.rs と retained_actions.rs から移動 | 59/59 行、独立した利用側のモデル 16 + 3 件 |
| 親の割当、子の表示と入力 | composition/layout.rs、diagnostics_list/adapter/{frame,groups}.rs | 103/104 → 104/104、93/93、123/123 行 |
| フレーム記録 | egui/accesskit_frame.rs と ledger.rs、projection.rs。親と子の記録先を統一し、root の確定時に回収 | 19/19、107/107、46/46 行 |
| 転送・検証、保存 | consumer_artifact_plan の execution、evidence と stage_output.rs、stage_output/manifest.rs | 保存側 59/59、84/84 行。実行側を含む単体 59 件 |
| 公開の型、選択、クリック、保存と失敗 | 公開アダプタ、保持、plan の 3 バイナリ | 独立した利用側で 26、14、10 件 |

局所の比較は 632 件から 647 件へ増え、失われたテストは 0 件。
groups.rs の見出しの分岐、非交差、一括行スキップの実行回数は
順に 294 → 694、14 → 316、20 → 42。総行数だけが一致する負例も検査する。
ローカルの記録は `tmp/verification/ui-separation-251/{pre,validated}.{lcov,log,json}`。
候補の局所署名は `db7b2a234fc63c884e419436f9d69177f0cbd18278568b3250d8a2841b563bc0`。
これは全体の行・関数の計測や他 OS での検査を代替しない。

### 配布物を使う検査

`cargo package -p katana-ui-core --locked --allow-dirty` で作成した候補
（SHA-256 `aceacf2c9571a134b14907f6b07078093c55539477b9732b3f1046705fb71676`）と
crates.io の 0.9.0 を別々の workspace で検査し、5 バイナリ、同じ 69 件がそれぞれ成功した。
この比較では同じ版名なので metadata の source と候補ディレクトリを照合する。
配布物に含まれる Rust ファイルを手元のソースと照合し、正規化された manifest の
パッケージ・feature・依存を検査する。候補の検査前後で局所署名が一致した。
手元に保存した比較ログと同一バイトの配布物は `tmp/verification/ui-separation-251/paired-validated/` に置いた。

```sh
rtk proxy python3 scripts/maintenance/cargo_guard.py run -- python3 scripts/ui_consumer/verify.py 0.9.0 --compare target/package/katana-ui-core-0.9.0.crate
```

将来の公開時には公開した版を指定して `--registry` 単独でも実行する。
基準版に対する試行と、変更の公開後の結果は分けて保存する。
