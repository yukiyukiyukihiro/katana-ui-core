# 検証結果と一時ファイルの所有者

## 一時領域

各呼び出しが専用の TempDir を保有し、最後の検査または子プロセス終了後に破棄する。
共有するテスト用エンコーダーは静的な弱参照を介して取得し、
利用側が保持する最後の強参照を解放するとコンパイル元の一時領域を回収する。
Linux は実行ファイルをハードリンクし、それ以外ではファイルをコピーする。
各テストの設定ファイルと出力先は共有しない。

| 生成箇所 | 所有者と最終利用 | 代表テスト |
| --- | --- | --- |
| variable-motion | variable_viewport/tests、ステージの復号後まで | staging_encoder_writes_and_decodes_png_with_a_file |
| motion | motion_artifact_writer/tests、欠落と復号失敗の確認まで | rejects_missing_encoder_and_decode_failure |
| motion-process | process/tests、無効な入力を拒否するまで | write_rejects_invalid_and_non_rgba_png_payloads |
| full-root | full_root_artifact_writer/tests、出力の照合まで | write_produces_png_and_manifest_with_expected_metadata |
| consumer-plan | consumer_artifact_plan/tests、前段への副作用の検査まで | cleanup_stage_output_removes_only_failed_stage_artifacts |
| native-fake-ffmpeg | fake_ffmpeg/compiled、最後の利用者の解放まで | fake_encoders_keep_separate_specs |
| text-command-root-artifact | Storybook の text_command_root_storybook_artifact、出力失敗の確認まで | write_artifact_rejects_file_path_output_root |

`scripts/verify_test_lifetime.py` でビルド後の実テストプロセスに限って TMPDIR、TEMP、TMP を指定する。
直列2回と同時2プロセスの終了後、親を削除する前に中身を検査する。
`scripts/temp_lifetime/check.py --self-test` は失敗終了と中断で残したファイルの検出を確認する。
強制終了ではテスト自身による破棄を保証できない。使用中の親や名前だけ一致する過去の出力は削除しない。

## 過去の出力

macOS arm64 で旧形式の候補を調査。所有者・生成規則・中身・ファイル識別子・利用中のプロセスを確認し、
実行直前に再判定した。親のリンクは受け入れず、子のリンク先をたどらない。
件数はディレクトリ単位、割当量は同一のデバイスと inode の重複を除き st_blocks × 512 を合算した。

| 調査時点 | 件数 | 割当バイト |
| --- | ---: | ---: |
| 適用前 | 13,508 | 18,190,336 |
| 回収後 | 113 | 16,683,008 |
| 差 | 13,395 | 1,507,328 |

保持した内訳は判定対象外101、内容未確定5、発生元不明2、ハードリンク2、サイズ等1、JSON形式異常2。
再走査の回収候補は0。手元の検査結果は `tmp/verification/ui-separation-251/` の
reviewed.json、recovered.json、rescan.json に分け、個人の環境の絶対パスやプロセス情報を配布物に含めない。

### 基準の再現

`rtk proxy python3 scripts/maintenance/cargo_guard.py run -- python3 scripts/temp_lifetime/baseline.py tmp/verification/ui-separation-251/pre-migration-results`
は、候補の比較出力を隣の `encode/` に用意してから実行する。出力先は毎回新しい名前を選ぶ。
git archive の 04461aff を一時領域でビルドし、対象の実テストを各1回実行した。
本体6件で最上位12ディレクトリ、Storybook 1件で1ディレクトリが残り、
その内部を含めて32エントリを記録した。検査完了後に専用領域を回収した。
さらに TextSurface 19件と CommandChrome 36件の全ファイルについて変更前と変更後の
PNG、GIF、manifest がバイト単位で一致した。フレーム数と出力数は区別している。

候補は `rtk proxy python3 scripts/maintenance/cargo_guard.py run -- python3 scripts/verify_test_lifetime.py`
で検査した。7系統のテストをそれぞれ4回実行し、終了時の残存は0件。
同時利用する2つのハンドルが同じコンパイル元を取得し、一方の解放後にもう一方が生存することも検査した。
手元の結果は `leases-fixed/leases.log` と `leases-fixed/isolation.log`。
