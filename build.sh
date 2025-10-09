#!/bin/bash
set -euo pipefail

echo "=== Rust Network CLI 构建脚本 ==="

# 确认在项目根目录
if [ ! -f "Cargo.toml" ]; then
    echo "错误: 请在 Rust 项目根目录下运行此脚本 (未找到 Cargo.toml)"
    exit 1
fi

# 可选参数
SKIP_TEST=false
RELEASE_ONLY=false
for arg in "$@"; do
  case $arg in
    --skip-test) SKIP_TEST=true ;;
    --release-only) RELEASE_ONLY=true ;;
  esac
done

# 检查 Rust
if ! command -v cargo &>/dev/null; then
    echo "错误: 未找到 cargo，请安装 Rust"
    exit 1
fi

# 检查 UPX 是否安装
if ! command -v upx &>/dev/null; then
    echo "警告: 未找到 UPX，无法压缩发布版二进制文件"
fi

echo "Rust 版本:"
cargo --version

start_time=$(date +%s)

echo -e "\n=== 清理旧构建 ==="
cargo clean

echo -e "\n=== 检查代码 ==="
cargo check

if [ "$RELEASE_ONLY" = false ]; then
    echo -e "\n=== 构建调试版本 ==="
    cargo build
fi

echo -e "\n=== 构建发布版本 ==="
cargo build --release

if [ "$SKIP_TEST" = false ]; then
    echo -e "\n=== 运行测试 ==="
    cargo test -- --nocapture | tee test_output.log
    rm -rf test_output.log
fi

# 获取调试版和发布版的文件路径
DEBUG_BIN="target/debug/$(basename $(pwd))"
RELEASE_BIN="target/release/$(basename $(pwd))"

# 使用 strip 去除符号信息
if [ -f "$RELEASE_BIN" ]; then
    echo -e "\n=== 使用 strip 去除符号表 ==="
    strip "$RELEASE_BIN"
fi

# 如果 UPX 可用，压缩发布版二进制文件
if command -v upx &>/dev/null && [ -f "$RELEASE_BIN" ]; then
    echo -e "\n=== 使用 UPX 压缩发布版 ==="
    upx --best --lzma "$RELEASE_BIN"
fi



end_time=$(date +%s)

echo -e "\n=== 构建结果 ==="
[ -f "$DEBUG_BIN" ] && echo "调试版: $(du -h "$DEBUG_BIN" | cut -f1)"
[ -f "$RELEASE_BIN" ] && echo "发布版: $(du -h "$RELEASE_BIN" | cut -f1)"
echo "总耗时: $((end_time - start_time)) 秒"

echo -e "\n=== 使用示例 ==="
echo "  cargo run -- server --host 127.0.0.1 --port 8080"
echo "  cargo run -- client --host 127.0.0.1 --port 8080 --payload 'Hello'"
