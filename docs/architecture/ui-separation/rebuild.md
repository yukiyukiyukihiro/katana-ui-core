# 再構築の比較

`rtk proxy python3 scripts/maintenance/cargo_guard.py run -- python3 scripts/ui_comparison/rebuild.py tmp/verification/rebuild`
で一時領域内にソースを複製し、`rtk proxy python3 scripts/ui_comparison/summarize.py tmp/verification/rebuild` で集計する。
対象は dev ビルドの Storybook、診断の結合試験、および B だけが使う検証用変換プロセス。
各回の初回は第三者依存のみを温めた状態で開始する。
変更なし、モデルの型注記、親の高さ、エンコード時の遅延、結合試験の文字列を順に変更した。
各行の差分は直前の条件に対するもの。初回に全依存を取得する時間、正式CIの所要時間は含まない。

基準 04461aff、比較ソース SHA-256 `d87f072fe6131b400ea08dca681b64977bb5f42febb84bde2efab81314d4bc94`。
lock は設計書と同じ。macOS arm64、12 CPU、96 GiB、rustc 1.101.0、jobs 4、debug 0、incremental 1。
順序は AB、BA、AB。全36試行の終了は0。
独立プロセスを追加してもモデルと親の変更で再構築が必要なことは変わらず、
同じパッケージに追加した実験用の実行ファイルも再リンクされた。
実測範囲が重なるため、繰り返しの短縮を採用根拠にできない。
直接呼出しを維持し、プロセス失敗時の処理、実行ファイルの配布、入出力形式の保守を増やさない。

| 経路 | 条件 | 秒 | 中央値 | 範囲 | 最大RSS (MiB) | 再構築対象 |
|---|---|---|---|---|---|---|
| A | first | [27.598, 44.881, 35.661] | 35.661 | 27.598–44.881 | 2095.9 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook |
| A | unchanged | [1.107, 2.851, 2.085] | 2.085 | 1.107–2.851 | 115.0 | なし |
| A | model | [11.242, 30.593, 13.729] | 13.729 | 11.242–30.593 | 1898.2 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook |
| A | height | [11.241, 30.98, 17.364] | 17.364 | 11.241–30.98 | 1860.7 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook |
| A | encoder | [6.681, 22.569, 6.155] | 6.681 | 6.155–22.569 | 939.3 | katana-ui-core-storybook, katana_ui_core_storybook |
| A | test | [1.523, 6.819, 2.789] | 2.789 | 1.523–6.819 | 510.7 | egui_diagnostics_list_adapter_contract |
| B | first | [32.85, 34.046, 29.474] | 32.85 | 29.474–34.046 | 2048.2 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook, story_comparison_encoder |
| B | unchanged | [4.267, 4.688, 1.13] | 4.267 | 1.13–4.688 | 115.1 | なし |
| B | model | [37.1, 16.384, 14.061] | 16.384 | 14.061–37.1 | 1884.8 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook, story_comparison_encoder |
| B | height | [38.491, 20.691, 11.71] | 20.691 | 11.71–38.491 | 1860.7 | egui_diagnostics_list_adapter_contract, katana-ui-core-storybook, katana_ui_core, katana_ui_core_storybook, story_comparison_encoder |
| B | encoder | [16.814, 15.614, 4.931] | 15.614 | 4.931–16.814 | 937.6 | katana-ui-core-storybook, katana_ui_core_storybook, story_comparison_encoder |
| B | test | [2.665, 5.705, 1.454] | 2.665 | 1.454–5.705 | 512.1 | egui_diagnostics_list_adapter_contract |

## 実フレームの変換

同じ dev ビルドの Storybook と比較用 example を用いる。最初に Storybook が作った PNG を両案とも同じ順番で開く。
A は呼び出し元で共通の変換処理を実行し、B は同じ実行ファイルの子プロセスへパスを渡す。
どちらも同じ RGBA に戻して PNG と GIF へ変換し、シナリオ固有の manifest をコピーする。
比較用のコードが manifest の意味を作り直すことはない。元の manifest のイベントとハッシュは
Storybook の artifact テストで照合する。

```sh
rtk proxy python3 scripts/maintenance/cargo_guard.py run -- cargo build --locked -p katana-ui-core-storybook --example story_comparison_encoder --bin katana-ui-core-storybook
rtk proxy python3 scripts/ui_comparison/encode.py tmp/verification/encode-run
```

macOS arm64、12 CPU、96 GiB、同じフォント環境・シナリオと倍率、デバッグ版。
バイナリの SHA-256 は Storybook が `a5ff8fe8e62488721779b95b37d353b9429af4e4fcc0c0ac85649d0238c178e8`、
比較側が `b551412dd94a0efb5ab59d2e4efd5db2058ec2dc07dd3fc8969e80a8fc7706c5`。
再構築比較とは別の測定で、比較側に共通エンコーダーを接続した時点のコードを両案に使った。
実行順は AB、BA、AB。実フレームの初回取得と保存に TextSurface 40.66 秒、CommandChrome 224.12 秒を要した。
次表の全体には共通の初回取得を含めず、入力 PNG の読込、起動、変換、書込、再読込と照合を含めた。
変換欄は変換から書込まで。RSS は macOS の time -l の最大常駐量、単位は MiB。複数プロセスの合算値ではない。

| 入力・経路 | 全体の3回（秒） | 中央値と範囲 | 変換の3回（秒） | 中央値と範囲 | 最大RSSの3回 |
| --- | --- | --- | --- | --- | --- |
| 17枚 A | 38.85、36.71、35.21 | 36.71（35.21〜38.85） | 35.80、34.61、33.24 | 34.61（33.24〜35.80） | 61.2、60.5、62.0 |
| 17枚 B | 36.94、40.26、34.18 | 36.94（34.18〜40.26） | 34.80、37.94、32.02 | 34.80（32.02〜37.94） | 60.6、60.5、61.3 |
| 34枚 A | 217.42、261.10、222.20 | 222.20（217.42〜261.10） | 207.75、248.53、211.50 | 211.50（207.75〜248.53） | 249.4、369.6、369.7 |
| 34枚 B | 239.59、225.91、213.81 | 225.91（213.81〜239.59） | 230.35、216.06、204.62 | 216.06（204.62〜230.35） | 369.2、369.3、369.3 |

17枚の出力は各1,434,651バイト、34枚は各3,546,042バイト。
PNG の画素と寸法、同じデコーダーでの GIF の画素、順番と各160msの遅延、
ファイル名、JSON の内容を照合した。12回とも終了0。
空入力とファイルを出力先にした場合は両方式で非0、既存ファイルに変化なし。
不正寸法は同じエンコーダーの単体テストで確認する。
B の全体時間の中央値はどちらも A を上回ったため、A を維持する。

実験後は Cargo の共有ロックを保持する区間を実行ファイルのコピーと SHA-256 の照合までに限定した。
一時コピーは変換と結果の照合を終えてから回収する。元の実験の時間にはこのコピーを含めない。
