# リリース工程の状態ゲート

手動の完了チェックではなく、Git・実行結果・GitHubから状態を算出する。

| 状態 | 根拠 | 必須となる工程 |
| --- | --- | --- |
| 未コミット差分なし | 変更・未追跡ファイルを含む実際のGit状態 | 証跡生成、Ready、マージ、公開 |
| 局所検証済み | 固定パイプラインの実終了結果、実行前後の入力指紋、実行環境 | Ready、全量CI開始、マージ、公開 |
| レビュー済み | 現在のPR headへの信頼済みBotのレビュー完了と、未解決thread 0件 | Ready、全量CI開始、マージ、公開 |
| 全量CI済み | 同じPR headの必須7チェックと実行元workflowの成功 | マージ、公開 |

`ci/local-verification.json` は `just release-local-verification` が実行結果から作る。入力指紋はソース・テスト・依存lock・設定・検査スクリプトを含む。文書と一時証跡、および自己参照になるこのreceiptは指紋から除く。未知の追跡ファイルは既定で含める。ReadyとマージではローカルのRust/Cargo・profile等の実行環境も照合する。

receipt自体の追記でテスト結果を失効させないため、対象コードを先に署名コミットし、検証後にreceiptを同じリリースコミットへamendする。Readyとマージでは、最終的なローカルHEADとGitHubのPR headが一致しなければ進めない。

通常の修正と局所テストは未コミットのまま実行できる。工程を進める資格となる証跡だけを、固定したclean候補から生成する。

```sh
rtk proxy just release-local-verification
# 生成されたreceiptを確認し、同じ署名コミットへamendしてDraft PRへpushする。
# Draftのレビューと各指摘へのreply/resolveを完了する。
rtk proxy just release-state 163
rtk proxy just release-ready 163
# 最新headの必須CI成功後に実行する。
rtk proxy just release-merge 163
```

局所検証からマージまでは同じ実行環境を使う。環境や入力が変わった場合は証跡を作り直す。失敗・欠落・不一致を手動booleanで成功へ変更する入口は設けない。

Draftでは通常三OS・native三OS・厳格preflightの入口で未通過とし、レビュー完了とReady化の後に必須7件を実行する。merge後のpush起動とReleaseのnative検査は重複させない。

全量CIは局所receiptで省略しない。CIはOSをまたぐ局所検証の資格を入力指紋で照合した上で、その環境の必須検査をすべて実行する。レビュー・CIはPR headへ、ビルド・公開は実際のイベントのcheckout SHAへ結び付け、merge SHAとPR headを混同しない。

公開Actionsも`candidate-admission`を通過するまでnative検査・ビルド・公開へ進めない。手動起動による公開も、現在のmerge SHAに対応するレビュー済みrelease PRと同じ必須CIを要求する。独立した手動のrelease-preflight品質検査は維持する。

## ローカル検査と macOS の再利用

最初に実装を署名コミットし、未追跡を含む差分をなくす。新規リリースで全量検査も実行する場合は、
`rtk proxy just VERSION=vX.Y.Z release-verified-check` を使う。この入口で局所検査、
`storybook-check`、通常の `release-check` を実行し、成功した一組の結果だけを
`ci/local-verification.json` に書く。同じ候補に個別の `release-check` を重ねる必要はない。
生成した証跡は内容を確認し、同じコミットに署名付きで取り込む。

修正後は `rtk proxy just release-local-verification` が実行範囲を選ぶ。

| 入力 | ローカルで行うこと |
| --- | --- |
| 同じツリーと環境で有効な結果がある | 証跡を照合して終了 |
| 文書だけ、または既存の判定が更新を認める設定・検査コード | 対応する検査だけを実行。設定・文書の検査に失敗したら終了 |
| 製品、依存、未分類の変更、環境の不一致 | 局所検査を一式実行 |
| 直前にコミットしたツリーと検査環境が同じで15分以内 | pre-commit の全ガードの成功だけを再利用 |

push 時は現在のブランチ、送信先、リモートの master、HEAD、未反映の差分と実行環境を照合する。
署名対象に入れた証跡を、レビュー後の macOS ジョブで確認する。対象は同一リポジトリの
リリースPRで、現行の master が唯一の親となる所有者の署名済みコミットに限る。
GitHub の署名判定、PR の head とマージ対象ツリー、検査入力、Apple Silicon、Rust と Cargo の版、
検査コマンド、終了結果、開始から24時間以内という条件をすべて確認する。

CI は手元の記録と実際のランナーの Cargo 設定を照合する。ターゲット、コンパイラのオプション、
ラッパー、設定ファイル、プロファイル（デバッグアサーションとオーバーフロー検査を含む）を対象にする。
ビルドの並列数と出力先は別のマシンでもよい。ツールチェーンと設定は実体で照合する。
両方の macOS ジョブで `CARGO_INCREMENTAL=0` を使う。通常のテストとビルドではさらに
`CARGO_PROFILE_DEV_DEBUG=line-tables-only` と `CARGO_PROFILE_TEST_DEBUG=line-tables-only`
を指定している。手元で再利用を狙うジョブの設定は署名からマージまで同じにする。

- 通常の局所検査では native IME の3コマンド、書式、AST、raster-host だけを再利用する。
- 全量検査の成功もある場合に限り、macOS の型、lint、テスト、Storybook の結果も使う。
- 証跡の不足、署名や環境の不一致、API 取得失敗時は該当ジョブで検査を実行する。
  文書や設定用に更新した証跡を元の macOS 実行結果として使い回さない。

必須チェックの名前と数は同じ。Windows、Linux の全量カバレッジ、配布用バイナリ作成、
レビューと公開判定は macOS の結果で代替しない。
