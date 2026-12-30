## 1. 公開契約
- [x] 1.1 #270 単独・一括・グループでの個別確定、取消、固定失効、履歴と選択を tab_close_confirmation_contract で検証する。
- [x] 1.2 #271 末尾操作の可視性、対象ID、入力の排他性を tab_surface_contract で検証する。
- [x] 1.3 #271 描画倍率と入力領域の一致を raster_tab_surface_contract で検証する。
- [x] 1.4 #272 表の範囲、描画、リンク入力と非リンクの負例を raster_table_span_contract と raster_table_layout_contract で検証する。

## 2. リリース
- [x] 2.1 直接依存、推移依存と両方のlockを照合する。
- [ ] 2.2 局所検査と正式ゲートを実施し、単一のDraftでレビュー・必須CIを通す。
- [ ] 2.3 Actionsの公開後に独立した利用側でregistryの公開契約を検証する。
