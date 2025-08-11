#!/bin/bash

# 构建 WASM 模块
echo "Building WASM module..."

# 确保安装了必要的工具
if ! command -v wasm-pack &> /dev/null; then
    echo "wasm-pack not found. Installing..."
    curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
fi

# 构建 WASM 包
wasm-pack build --target web --out-dir pkg

# 检查构建是否成功
if [ $? -eq 0 ]; then
    echo "✅ WASM build completed successfully!"
    echo "Generated files in pkg/ directory:"
    ls -la pkg/
else
    echo "❌ WASM build failed!"
    exit 1
fi

echo ""
echo "To use the WASM module in your web application:"
echo "1. Copy the pkg/ directory to your web project"
echo "2. Import the module in your JavaScript:"
echo "   import init, { ImageStackProcessor } from './pkg/image_stack_wasm.js';"
echo "3. Initialize the WASM module before use:"
echo "   await init();"
