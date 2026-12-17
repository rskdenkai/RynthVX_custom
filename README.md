# RynthVX Custom

基於 [LuoTianyiofRabbit/rynthvx](https://github.com/LuoTianyiofRabbit/rynthvx) 的私人自訂版本，針對功能、翻譯可編輯性、跨平台支援與渲染效能進行強化。

## 自訂修改內容

1. **SV2 (R3) 聲庫支援外掛立繪與頭像**
   - 支援在 SV2 (R3) 聲庫目錄（`<聲庫UUID>/<版本號>/` 或 `<聲庫UUID>/`）直接放置 `background.png`（立繪）與 `profile.png`（頭像），優先覆蓋內嵌圖檔。

2. **語言檔外部化（免重新編譯即可修改翻譯，並支援 R3 聲庫名稱中文化）**
   - 啟動時會自動讀取以下路徑的 `locales/*.json`（例如 `zh-tw.json`、`zh-cn.json`）與 `translations/*.txt`：
     - 主程式同目錄：`locales/`（Windows 安裝包與 macOS `RynthVX.app/Contents/Resources/locales/` 均會自動釋出）
     - 使用者設定／資源目錄（如 Windows 的 `%APPDATA%\RynthVX\locales\`，VST3/ARA2 外掛亦可讀取）
   - 支援翻譯 R3 聲庫與廠商名稱：直接在對應語系 `.json` 中追加 `"Yi Wei": "依惟"` 等鍵值對，重啟程式即可生效。

3. **渲染與推論效能優化**
   - 消除 `IntegerMatrix` 逐幀堆積體記憶體配置（改用堆疊緩衝區）。
   - 為浮點矩陣運算加入 `AVX2 + FMA` 加速與 `matrixmultiply::sgemm` 批次矩陣乘法。
   - 放寬 Intel 處理器的自動執行緒上限（由 8 提升至 16）。
   - 啟用 `lto = "fat"` 最佳化發佈建置。

4. **Windows 與 macOS (x64) 建置與發佈**
   - 支援透過 GitHub Actions（`.github/workflows/Build and Release(EXE+VST3+ARA2).yml`）建構 Windows（`.exe` 安裝包 + VST3/ARA2）與 macOS Intel x64（`RynthVX-macos-x86_64.pkg`，含獨立程式與 VST3/ARA2）並發佈至 Release。
   - 已移除排程自動同步上流的工作流程（改為手動更新）。

## 手動建構

```bash
# Windows / Linux
cargo build --release --locked --bins
cargo build --release --locked -p rynthv_plugin_vst3 -p rynthv_ara_vst3

# macOS (x64)
cargo build --release --locked --target x86_64-apple-darwin -p rynthvx -p rynthv_plugin_vst3 -p rynthv_ara_vst3 --lib --bin rynthvx
bash installers/package.sh
```

## 授權條款

依原專案採用 [MIT License](LICENSE)。
