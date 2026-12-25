# RynthVX Custom

基於 [LuoTianyiofRabbit/rynthvx](https://github.com/LuoTianyiofRabbit/rynthvx) 的私人自訂版本，目前對齊上流 `v1.4.0-ae4b589`。

## 自訂修改內容

1. **SV2 (R3) 聲庫支援外掛立繪與頭像**
   - 支援在 SV2 (R3) 聲庫目錄（`<聲庫UUID>/<版本號>/` 或 `<聲庫UUID>/`）直接放置 `background.png`（立繪）與 `profile.png`（頭像），優先覆蓋內嵌圖檔。

2. **語言檔外部化與聲庫名稱翻譯（免重新編譯）**
   - 啟動時自動讀取以下路徑的 `locales/*.json`（例如 `zh-tw.json`、`zh-cn.json`）與 `translations/*.txt`：
     - 主程式同目錄：`locales/`（Windows 安裝包會自動釋出獨立語系 JSON）
     - 使用者設定／資源目錄（如 `%APPDATA%\RynthVX\locales\`，VST3/ARA2 外掛亦可讀取）
   - 支援翻譯 R3 聲庫與廠商名稱：直接在對應語系 `.json` 追加 `"Yi Wei": "依惟"` 等鍵值對，重啟即生效；音軌清單亦會同步顯示翻譯後名稱。

3. **編輯體驗調整**
   - **音素時值面板支援上下拖曳調整大小**（頂部加入 5px 分隔條，範圍 `64.0..=500.0`）。
   - **按住 Shift 移動音符僅允許上下移動**：於鋼琴捲簾拖曳音符時按住 `Shift` 會鎖定水平位移（`delta = 0`），單按 `Ctrl` 則鎖定音高僅左右移動。

4. **渲染與推論效能優化**
   - 消除 `IntegerMatrix` 逐幀堆積體記憶體配置（改用堆疊緩衝區）。
   - 浮點矩陣運算加入 `AVX2 + FMA` 加速與 `matrixmultiply::sgemm` 批次矩陣乘法。
   - 放寬 Intel 處理器自動執行緒上限（由 8 提升至 16）。
   - 啟用 `lto = "fat"` 最佳化發佈建置。

5. **本地 Windows x64 Self-hosted Runner 建置與發佈**
   - 透過 GitHub Actions（`.github/workflows/Build and Release(EXE+VST3+ARA2).yml`）在本地 Windows x64 Runner（`rynthvx-win-x64`）建構 `.exe` 安裝包與 VST3/ARA2 外掛並發佈至 Release。
   - 已移除 macOS 建置任務與排程自動同步腳本（改為手動同步更新）。

## 手動建構（Windows x64）

```bash
cargo build --release --locked --bins
cargo build --release --locked -p rynthv_plugin_vst3 -p rynthv_ara_vst3
```

## 授權條款

依原專案採用 [MIT License](LICENSE)。
