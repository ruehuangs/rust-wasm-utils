# 🦀 WASM 图片堆叠处理器 - 项目结构

清理后的项目结构，只保留 WASM 相关的核心文件。

## 📁 项目结构

```
wasm-image-stack/
├── 📄 Rust WASM 核心
│   ├── Cargo.toml              # Rust 项目配置
│   ├── Cargo.lock              # 依赖锁定文件
│   ├── build.sh                # WASM 构建脚本
│   └── src/                    # Rust 源代码
│       ├── lib.rs              # 主要 WASM 模块
│       └── utils.rs            # 工具函数
│
├── 📦 构建输出
│   ├── pkg/                    # WASM 构建产物
│   │   ├── image_stack_wasm.js         # JS 绑定
│   │   ├── image_stack_wasm_bg.wasm    # WASM 二进制
│   │   ├── image_stack_wasm.d.ts       # TypeScript 定义
│   │   ├── image_stack_wasm_bg.wasm.d.ts
│   │   ├── package.json        # NPM 包配置
│   │   └── README.md           # 包说明
│   └── target/                 # Rust 构建缓存
│
├── 🌐 前端界面
│   └── wasm-image-stack.html   # WASM 版本的完整前端
│
└── 📚 文档
    ├── README.md               # 项目主文档
    ├── WASM_README.md          # WASM 详细文档
    ├── WASM_API_DOCUMENTATION.md  # API 使用文档
    ├── QUICK_START.md          # 快速开始指南
    ├── TECHNICAL_SPECS.md      # 技术规格文档
    ├── ANTIALIASING_GUIDE.md   # 抗锯齿功能指南
    ├── ASTRO_INTEGRATION.md    # Astro 集成指南
    └── PROJECT_STRUCTURE.md    # 本文档
```

## 🗂 文件说明

### 🦀 Rust WASM 核心

#### `Cargo.toml`
Rust 项目配置文件，定义依赖和构建设置：
- wasm-bindgen: WASM 绑定生成
- web-sys: Web API 绑定
- console_error_panic_hook: 错误处理

#### `src/lib.rs`
主要的 WASM 模块，包含：
- `ImageStackProcessor` 类
- 图片处理算法（最大值、最小值、平均值、加法混合）
- 抗锯齿处理
- 透明背景支持
- 交互分析功能

#### `src/utils.rs`
工具函数，包含：
- 错误处理设置
- 调试辅助函数

#### `build.sh`
WASM 构建脚本：
```bash
#!/bin/bash
wasm-pack build --target web --out-dir pkg
```

### 📦 构建输出

#### `pkg/` 目录
wasm-pack 生成的构建产物：
- **image_stack_wasm.js**: JavaScript 绑定文件
- **image_stack_wasm_bg.wasm**: 编译后的 WASM 二进制文件
- **image_stack_wasm.d.ts**: TypeScript 类型定义
- **package.json**: NPM 包配置

#### `target/` 目录
Rust 编译器生成的构建缓存，包含：
- debug/ - 调试版本构建文件
- release/ - 发布版本构建文件
- wasm32-unknown-unknown/ - WASM 目标构建文件

### 🌐 前端界面

#### `wasm-image-stack.html`
完整的 WASM 版本前端界面，包含：
- 文件上传功能
- 多种混合模式选择
- 透明背景控制
- 抗锯齿参数调整
- 实时像素分析
- 点击高亮功能
- 结果下载

### 📚 文档系统

#### 主要文档
- **README.md**: 项目概览和基本使用
- **WASM_README.md**: WASM 版本的详细说明
- **WASM_API_DOCUMENTATION.md**: 完整的 API 使用文档

#### 专项指南
- **QUICK_START.md**: 5分钟快速上手
- **TECHNICAL_SPECS.md**: 技术规格和性能数据
- **ANTIALIASING_GUIDE.md**: 抗锯齿功能详解
- **ASTRO_INTEGRATION.md**: Astro 框架集成指南

## 🚀 使用流程

### 1. 构建 WASM 模块
```bash
# 方法1: 使用构建脚本
./build.sh

# 方法2: 直接使用 wasm-pack
wasm-pack build --target web --out-dir pkg
```

### 2. 启动本地服务器
```bash
# Python 3
python3 -m http.server 8000

# Node.js
npx serve .

# 其他静态服务器
```

### 3. 访问应用
```
http://localhost:8000/wasm-image-stack.html
```

## 🔧 开发工作流

### 修改 Rust 代码
1. 编辑 `src/lib.rs` 或 `src/utils.rs`
2. 运行 `./build.sh` 重新构建
3. 刷新浏览器查看效果

### 修改前端代码
1. 编辑 `wasm-image-stack.html`
2. 直接刷新浏览器查看效果

### 添加新功能
1. 在 `src/lib.rs` 中添加 Rust 方法
2. 使用 `#[wasm_bindgen]` 标记导出
3. 重新构建 WASM 模块
4. 在前端 JavaScript 中调用新方法

## 📊 文件大小

| 文件类型 | 大小范围 | 说明 |
|---------|----------|------|
| WASM 二进制 | 60-90KB | 压缩后的核心算法 |
| JS 绑定 | 10-15KB | JavaScript 接口代码 |
| HTML 前端 | 15-25KB | 完整的用户界面 |
| 文档 | 200-500KB | 完整的使用文档 |

## 🎯 核心特性

### ✅ 已实现功能
- 🦀 高性能 Rust WASM 处理
- 🎨 4种图片混合算法
- 🔧 智能抗锯齿处理
- 🎯 精确点击高亮分析
- 🌈 透明背景支持
- 📱 响应式用户界面
- 📊 实时性能监控

### 🔮 扩展可能
- GPU 加速 (WebGPU)
- 更多混合算法
- 批量处理支持
- 视频帧处理
- 机器学习增强

## 🛠 维护说明

### 定期任务
- 更新 Rust 依赖: `cargo update`
- 重新构建 WASM: `./build.sh`
- 检查文档同步性

### 版本管理
- 主版本: 重大功能变更
- 次版本: 新功能添加
- 补丁版本: Bug 修复和优化

---

**项目状态**: 生产就绪  
**最后清理**: 2025年8月10日  
**维护者**: Augment Agent
