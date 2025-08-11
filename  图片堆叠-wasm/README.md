# 🎨 OffscreenCanvas 图片堆叠处理器

使用现代 Web 技术实现的高性能图片最大值堆叠处理系统，支持交互式像素分析。

## ✨ 功能特性

### 🚀 核心功能
- **OffscreenCanvas 处理**: 利用后台Canvas进行高性能图片处理
- **Web Worker 多线程**: 避免阻塞主线程UI，提供流畅的用户体验
- **最大值堆叠算法**: 对每个像素位置取所有图片的最大RGB值
- **多种混合模式**: 支持最大值、最小值、平均值、加法混合

### 🎯 交互功能
- **鼠标悬停**: 实时显示像素坐标、RGB值和贡献图片信息
- **点击高亮**: 点击结果图片任意位置，高亮显示对该像素贡献最大值的原始图片
- **双重标记**: 同时在原始图片和堆叠结果上标记对应关系
- **亮度高亮**: 在堆叠结果上提高对应原始图片的亮度
- **单一高亮**: 同时只能有一个高亮位置，点击新位置自动取消之前的高亮
- **简洁效果**: 使用Canvas screen混合模式简洁地提高亮度
- **双击清除**: 双击结果画布可以清除当前高亮
- **精确定位**: 在原始图片上显示精确的像素位置标记
- **视觉反馈**: 高亮图片带有边框效果和十字准星定位
- **实时进度**: 处理过程中的进度条和性能统计

## 📁 文件结构

```
├── index.html                    # 主页面和项目介绍
├── image-stack-processor.html    # 基础版本处理器
├── advanced-image-stack.html     # 高级版本处理器
├── image-stack-worker.js         # Web Worker 脚本
├── image-stack.svg              # 原始SVG堆叠效果
├── img/                         # 图片资源目录
│   ├── 1.png ~ 8.png           # 待处理的图片
│   └── README.md
└── README.md                    # 本文档
```

## 🚀 快速开始

### 1. 启动本地服务器
```bash
# 使用 Python
python3 -m http.server 8000

# 或使用 Node.js
npx serve

# 或使用 PHP
php -S localhost:8000
```

### 2. 访问应用
打开浏览器访问: `http://localhost:8000`

### 3. 选择版本
- **基础版本**: 简单的最大值堆叠处理
- **高级版本**: 支持多种混合模式和高级功能

## 🎮 使用方法

### 基础操作
1. 点击"开始处理"按钮
2. 等待图片加载和处理完成
3. 查看处理结果

### 交互功能
1. **查看像素信息**: 鼠标悬停在结果图片上
   - 显示像素坐标 (x, y)
   - 显示RGB颜色值
   - 显示贡献该像素最大值的图片编号

2. **双重高亮显示**: 点击结果图片任意位置
   - **原始图片高亮**: 左侧预览区域显示贡献该像素最大值的原始图片
     - 显示彩色边框突出选中图片
     - 在原始图片上精确标记对应的像素位置
     - 基础版本: 简洁的圆圈标记 + 十字线
     - 高级版本: 专业的多层标记 + 角落准星
   - **原始图片亮度高亮**: 在堆叠结果上提高对应原始图片的亮度
     - 基础版本: 简洁的亮度提升效果
     - 高级版本: 同样的亮度提升效果
     - 使用Canvas screen混合模式提高亮度
     - 单一高亮模式，专注于当前选择的位置
     - 纯净的视觉效果，无额外标记
   - 更新图片信息说明

3. **清除高亮**: 双击结果图片清除当前高亮

4. **下载结果**: 点击"下载结果"保存处理后的图片

## 🔧 技术实现

### 最大值堆叠算法
```javascript
// 对每个像素位置取所有图片的最大RGB值
for (let i = 0; i < currentData.length; i += 4) {
    resultData[i] = Math.max(resultData[i], currentData[i]);         // Red
    resultData[i + 1] = Math.max(resultData[i + 1], currentData[i + 1]); // Green
    resultData[i + 2] = Math.max(resultData[i + 2], currentData[i + 2]); // Blue
    resultData[i + 3] = 255; // Alpha
}
```

### 交互检测算法
```javascript
// 找到对指定像素贡献最大值的图片
findContributingImages(x, y) {
    const pixelIndex = (y * width + x) * 4;
    const resultRGB = [resultData[pixelIndex], resultData[pixelIndex + 1], resultData[pixelIndex + 2]];
    
    return originalImages.filter((img, index) => {
        const imgRGB = [img.data[pixelIndex], img.data[pixelIndex + 1], img.data[pixelIndex + 2]];
        return imgRGB.some((value, i) => value === resultRGB[i]);
    });
}
```

## 🌐 浏览器支持

需要支持以下现代Web技术的浏览器:
- **OffscreenCanvas**: Chrome 69+, Firefox 105+, Safari 16.4+, Edge 79+
- **Web Workers**: 所有现代浏览器
- **Canvas 2D API**: 所有现代浏览器

## 🎯 应用场景

- **天体摄影**: 多张星空照片的最大值堆叠，突出星点
- **显微镜成像**: 多焦点图片合成，获得更大景深
- **HDR处理**: 多曝光图片合成
- **噪声降低**: 通过堆叠减少随机噪声
- **图像增强**: 突出图像中的亮部特征

## 🔍 性能优化

- **OffscreenCanvas**: 后台处理，不阻塞UI
- **Web Worker**: 多线程处理，充分利用CPU
- **批量处理**: 减少DOM操作次数
- **内存管理**: 及时释放不需要的图像数据
- **进度反馈**: 实时显示处理进度

## 🐛 故障排除

### 图片加载失败
- 确保使用HTTP服务器而非file://协议
- 检查图片路径是否正确
- 查看浏览器控制台的错误信息

### 处理失败
- 确保浏览器支持OffscreenCanvas
- 检查图片格式是否支持
- 尝试刷新页面重新开始

### 交互无响应
- 确保处理已完成
- 检查鼠标位置是否在画布范围内
- 查看控制台是否有JavaScript错误

## 🦀 Rust WASM 版本

现在提供了使用 Rust WebAssembly 实现的高性能版本：

### 构建 WASM 模块
```bash
# 安装 wasm-pack (如果未安装)
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# 构建 WASM 模块
chmod +x build.sh
./build.sh
```

### WASM 版本特性
- **🚀 高性能**: Rust 编译的 WASM 模块，处理速度更快
- **📁 文件上传**: 支持直接上传图片文件
- **🎯 精确交互**: 点击获取对应图片编号
- **🔧 多种算法**: 最大值、最小值、平均值、加法混合
- **💾 内存安全**: Rust 的内存安全保证

### 使用方法
1. 构建 WASM 模块: `./build.sh`
2. 启动本地服务器: `python3 -m http.server 8000`
3. 访问: `http://localhost:8000/wasm-image-stack.html`
4. 上传图片文件并选择处理模式

### WASM API 接口
```rust
// 主要方法
pub fn add_image(&mut self, image_data: &[u8], width: u32, height: u32)
pub fn process_max_stack(&mut self) -> Result<Uint8ClampedArray, JsValue>
pub fn get_contributing_image(&self, x: u32, y: u32) -> Result<u32, JsValue>
pub fn get_highlighted_image(&self, image_index: u32, opacity: f32) -> Result<Uint8ClampedArray, JsValue>
```

## 📈 未来改进

- [ ] 支持更多图片格式
- [ ] 添加更多混合模式
- [ ] 支持批量文件上传
- [ ] 添加图片预处理选项
- [ ] 支持结果图片的进一步编辑
- [ ] 添加处理历史记录
- [ ] 支持移动端触摸交互
- [ ] GPU 加速处理 (WebGPU)

## 📄 许可证

MIT License - 可自由使用和修改
