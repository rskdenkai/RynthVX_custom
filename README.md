# RynthVX Custom

基於 [LuoTianyiofRabbit/rynthvx](https://github.com/LuoTianyiofRabbit/rynthvx) 的私人自訂版本，針對功能、翻譯可編輯性與渲染效能進行強化。

## 自訂修改內容

1. **SV2 (R3) 聲庫外掛立繪與頭像**
   - 支援在 SV2 (R3) 聲庫目錄（`<聲庫UUID>/<版本號>/` 或 `<聲庫UUID>/`）直接放置 `background.png`（立繪）與 `profile.png`（頭像），優先覆蓋內嵌圖檔。

2. **語言檔外部化（免重新編譯即可修改翻譯）**
   - 啟動時會自動讀取以下路徑的 `locales/*.json`（例如 `zh-tw.json`、`zh-cn.json`）與 `translations/*.txt`：
     - 主程式同目錄：`locales/`（安裝程式會自動將獨立語系 JSON 釋出至此目錄）
     - 使用者設定／資源目錄（如 Windows 的 `%APPDATA%\RynthVX\locales\`，VST3/ARA2 外掛亦可讀取）
   - 直接編輯對應語系的 `.json` 檔案並重啟程式即可生效。

3. **渲染與推論效能優化**
   - 消除 `IntegerMatrix` 逐幀堆積體記憶體配置（改用堆疊緩衝區）。
   - 為浮點矩陣運算加入 `AVX2 + FMA` 加速與 `matrixmultiply::sgemm` 批次矩陣乘法。
   - 放寬 Intel 處理器的自動執行緒上限（由 8 提升至 16）。
   - 啟用 `lto = "fat"` 最佳化發佈建置。

4. **上流自動同步與發佈**
   - 透過 GitHub Actions（`.github/workflows/sync-upstream.yml`）每 6 小時檢查上流 Release，偵測到新版本時自動合併更新、重新匯出語言檔、建構安裝包與 VST3/ARA2 外掛並發佈至本庫 Release。

## 手動建構

```bash
cargo build --release --locked --bins
cargo build --release --locked -p rynthv_plugin_vst3 -p rynthv_ara_vst3
```

## 授權條款

依原專案採用 [MIT License](LICENSE)。
