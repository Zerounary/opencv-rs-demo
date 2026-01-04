# OpenCV Screen Match Demo

这个示例展示了如何使用 Rust + OpenCV 在 Windows 屏幕截图中搜索指定模板图像。

## 运行步骤

1. 安装系统依赖
   - Windows 需要预先安装 OpenCV 4.x，并确保 `OPENCV_LINK_LIBS`、`OPENCV_INCLUDE_PATHS`、`OPENCV_LINK_PATHS` 等环境变量可用，或按照 [opencv-rust 文档](https://github.com/twistedfall/opencv-rust) 配置。
   - 需要安装 LLVM/Clang（例如通过 [LLVM 官方安装包](https://github.com/llvm/llvm-project/releases) 或 `winget install LLVM.LLVM`）。仓库已经在 `.cargo/config.toml` 中写死了 `LLVM_CONFIG_PATH` 和 `LIBCLANG_PATH` 为 `D:/Develop/LLVM/bin/...`，请根据你的安装路径调整该文件即可，无需逐次设置环境变量。
   - 本项目使用 [`screenshots`](https://crates.io/crates/screenshots) crate 来截取屏幕。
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
