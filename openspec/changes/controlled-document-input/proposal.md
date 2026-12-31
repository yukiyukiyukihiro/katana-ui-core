## Why

前方削除ではキャレットが動かず、本文を再投影する際に編集後の選択範囲が届かなかった。文書の改行には Enter と Shift+Enter の同時指定も必要になる。

## What Changes

- 本文が変わった操作では、変更通知に続けて確定した UTF-8 バイト範囲を一度通知する。
- 改行の設定に `EnterOrShiftEnter` を追加し、送信との競合判定と入力判定を共有する。既定のフォーム動作を維持する。
- **BREAKING** 公開列挙型を網羅的に処理する場合は新しい値の分岐を追加する。

## Capabilities

### New Capabilities

- `controlled-document-input` 文書の編集後の確定範囲と改行キーの組み合わせを扱う。

## Impact

TextSurface の通知、TextArea の改行キー、公開ルートの入力契約に影響する。ホストは編集後の範囲を通知から取得できる。
