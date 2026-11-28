# VideoHub v0.1

Vue 3 / TypeScript / Tauri 2 的本機影片目錄播放器。僅使用有權播放的來源。內建公開測試素材；JSON 插件是宣告式目錄，非可執行網站解析器。

## Windows
安裝 Node.js 22、Rust stable、Visual Studio Build Tools（Desktop development with C++）、WebView2 Runtime。

```
npm install
npm run dev
npm run tauri -- dev
npm run tauri -- build --no-bundle
```

第一條 dev 是瀏覽器測試（單獨執行）；Tauri dev 會自行啟動 Vite，不需兩者同時執行。EXE 在 `src-tauri/target/release/videohub.exe`，目標 Windows 需 WebView2 Runtime。GitHub Actions > Windows portable EXE > Run workflow > Artifacts 下載。

## 插件
參考 public/plugins/demo.json，使用唯一 id，version=1，videos 包含 id/title/type/url（HTTPS，type 為 mp4 或 hls），可選 description。App 插件頁面匯入 JSON。來源必須允許播放；HLS.js 需要來源 CORS，無 DRM 或登入代理功能。收藏及進度存在本機 localStorage。

## iOS（尚未驗證）
需 macOS、Xcode、Apple 簽章及 iOS 裝置。安裝 Rust iOS targets：`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`。執行 `npm install`、`npm run tauri -- ios init`，使用 Xcode 設定 Team、唯一 Bundle Identifier 和 provisioning profile。以 `npm run tauri -- ios build` 建置，依實際簽章及 Xcode export 設定輸出 IPA。此版不提供未驗證的 iOS CI 簽章 workflow。

## 已知限制
尚無網站搜尋 API、遠端解析、字幕管理、DASH、跨裝置同步、正式安裝包或已簽章 IPA。搜尋僅限匯入的目錄。公開測試 URL 可用性未驗證。請勿匯入不可信任或未授權來源。

## v0.2.0 診斷預覽版
新增診斷頁面、Rust HEAD 請求與 HTTP 狀態分類。測試端點固定為 example.com，禁止轉址，不讀取內容。Cloudflare 403 案例為靜態示範。原 JSON 插件與播放器保留；尚未加入動態網站解析或 iOS 編譯。Rust 單元測試：`cd src-tauri; cargo test`。本版本未實際編譯驗證。
