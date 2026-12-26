# RynthVX Custom

基於 [LuoTianyiofRabbit/rynthvx](https://github.com/LuoTianyiofRabbit/rynthvx) 的個人自用分支。

> 此為 vibe coding 自用產物，不必提交 issue，更新也不一定及時；若有問題或建議，還請優先回報上游。

## 自訂修改

1. **SV2 (R3) 外部立繪與頭像**
   - 在 `<聲庫UUID>/<版本號>/` 或 `<聲庫UUID>/` 放置 `background.png`（立繪）與 `profile.png`（頭像），優先覆蓋內嵌圖檔。
2. **語言檔外置、聲庫名稱翻譯支援**
   - 啟動時自動載入 `locales/*.json`（如 `zh-tw.json`、`zh-cn.json`）與 `translations/*.txt`：
     - 主程式目錄：`locales/`
     - 使用者資源目錄：如 `%APPDATA%\RynthVX\locales\`
   - 手動在語系 JSON 追加鍵值對（如 `"Yi Wei": "依惟"`）即可翻譯 R3 聲庫與廠商名稱，重啟後同步套用至音軌清單。
3. **編輯器操作調整**
   - 音素時值面板頂部新增 5px 分隔條，支援上下拖曳調整高度（`64.0..=500.0`）。
   - 鋼琴捲簾拖曳音符時：`Shift` 鎖定垂直移動、`Ctrl` 鎖定水平移動。
4. **推論與建置效能優化**
   - `IntegerMatrix` 改用堆疊緩衝區，減少逐幀配置。
   - 浮點矩陣導入 `AVX2 + FMA` 與 `matrixmultiply::sgemm` 批次乘法。
   - Intel 處理器自動執行緒上限由 8 調升至 16。
   - Release 啟用 `lto = "fat"`。
5. **Windows x64 Self-hosted 發佈流程**
   - 透過 `.github/workflows/Build and Release(EXE+VST3+ARA2).yml` 於本機 runner（`rynthvx-win-x64`）建置並發布 Release。

## 建置
> 僅建置 Windows x64 版，不建置 VST/ARA2。

```bash
cargo build --release --locked --bins
cargo build --release --locked -p rynthv_plugin_vst3 -p rynthv_ara_vst3
```

## 授權條款
依原專案採用 [MIT License](LICENSE)。
