# OpenCV Screen Match Demo

这个示例展示了如何使用 Rust + OpenCV 在 Windows 屏幕截图中搜索指定模板图像。

核心功能已拆分为可复用模块（见 `src/lib.rs`），你可以直接把 `src/` 下的库代码复制到其他 Rust 项目中使用。

## 运行步骤

1. 安装系统依赖
   - Windows 需要预先安装 OpenCV 4.x，并确保 `OPENCV_LINK_LIBS`、`OPENCV_INCLUDE_PATHS`、`OPENCV_LINK_PATHS` 等环境变量可用，或按照 [opencv-rust 文档](https://github.com/twistedfall/opencv-rust) 配置。
   - 需要安装 LLVM/Clang（例如通过 [LLVM 官方安装包](https://github.com/llvm/llvm-project/releases) 或 `winget install LLVM.LLVM`）。仓库已经在 `.cargo/config.toml` 中写死了 `LLVM_CONFIG_PATH` 和 `LIBCLANG_PATH` 为 `D:/Develop/LLVM/bin/...`，请根据你的安装路径调整该文件即可，无需逐次设置环境变量。
   - 本项目默认启用 `screen` feature 以使用 [`screenshots`](https://crates.io/crates/screenshots) 截取屏幕（并在所有显示器上匹配）。如只想复用纯 OpenCV 匹配逻辑，可以在你的项目里禁用该 feature。
2. 构建
   ```bash
   cargo build --release
   ```
3. 运行
   ```bash
   cargo run --release -- <template_path> [threshold] [annotated_output]
   ```
   - `template_path`: 需要在屏幕上搜索的图像路径。
   - `threshold` (可选): 模板匹配阈值，范围 [0, 1]，默认 `0.85`。
   - `annotated_output` (可选): 若提供，将把匹配结果框绘制在截图上并保存到此路径。

程序将捕获主屏幕，执行 `TM_CCOEFF_NORMED` 模板匹配，并输出匹配坐标与得分，帮助快速定位 UI 元素。

## 复用方式（复制到其他项目）

- **[纯模板匹配]**
  - 复制：`src/lib.rs`、`src/error.rs`、`src/template_match.rs`
  - 你的 `Cargo.toml` 只需要：`opencv`
- **[屏幕截图 + 多显示器匹配]**
  - 额外复制：`src/screen_capture.rs`、`src/runtime.rs`
  - 你的 `Cargo.toml` 需要再加：`screenshots`（建议放在 feature 里）
