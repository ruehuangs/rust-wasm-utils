# 🦀 WASM 图片堆叠处理器 API 文档

完整的 Rust WebAssembly 模块 API 使用指南，包含所有方法的详细说明和使用示例。

## 📋 目录

- [快速开始](#快速开始)
- [核心类](#核心类)
- [图片管理方法](#图片管理方法)
- [处理算法方法](#处理算法方法)
- [交互分析方法](#交互分析方法)
- [配置方法](#配置方法)
- [使用示例](#使用示例)
- [错误处理](#错误处理)

## 🚀 快速开始

### 初始化 WASM 模块

```javascript
import init, { ImageStackProcessor } from './pkg/image_stack_wasm.js';

async function initializeWasm() {
    // 1. 初始化 WASM 模块
    await init();
    
    // 2. 创建处理器实例
    const processor = new ImageStackProcessor();
    
    console.log('WASM 模块初始化完成');
    return processor;
}
```

### 基本使用流程

```javascript
// 完整的使用流程示例
async function basicUsage() {
    const processor = await initializeWasm();
    
    // 添加图片数据
    processor.add_image(imageData, width, height);
    
    // 执行处理
    const result = processor.process_max_stack();
    
    // 分析结果
    const contributingImage = processor.get_contributing_image(x, y);
    
    console.log('处理完成');
}
```

## 🏗 核心类

### ImageStackProcessor

主要的 WASM 处理器类，提供图片堆叠和分析功能。

```rust
// Rust 定义
pub struct ImageStackProcessor {
    images: Vec<Vec<u8>>,              // 图片数据
    width: u32,                        // 图片宽度
    height: u32,                       // 图片高度
    result_data: Option<Vec<u8>>,      // 处理结果
    original_images_data: Vec<Vec<u8>>, // 原始数据
    transparent_background: bool,       // 透明背景
    antialiasing_enabled: bool,        // 抗锯齿启用
    antialiasing_strength: f32,        // 抗锯齿强度
}
```

#### 构造函数

```javascript
const processor = new ImageStackProcessor();
```

**说明**: 创建新的图片堆叠处理器实例，自动初始化默认设置。

**默认设置**:
- 透明背景: 启用
- 抗锯齿: 启用，强度 0.5

## 📁 图片管理方法

### add_image()

添加图片数据到处理器。

```javascript
processor.add_image(imageData, width, height)
```

**参数**:
- `imageData: Uint8Array` - RGBA 格式的图片像素数据
- `width: number` - 图片宽度（像素）
- `height: number` - 图片高度（像素）

**返回值**: `void` (如果出错会抛出异常)

**使用示例**:
```javascript
// 从 Canvas 获取图片数据
const canvas = document.createElement('canvas');
const ctx = canvas.getContext('2d');
ctx.drawImage(img, 0, 0);
const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);

// 添加到处理器
try {
    processor.add_image(imageData.data, canvas.width, canvas.height);
    console.log('图片添加成功');
} catch (error) {
    console.error('添加图片失败:', error);
}
```

**注意事项**:
- 所有图片必须具有相同的尺寸
- 图片数据必须是 RGBA 格式（每像素 4 字节）
- 数据长度必须等于 `width × height × 4`

### get_image_count()

获取已添加的图片数量。

```javascript
const count = processor.get_image_count()
```

**返回值**: `number` - 图片数量

**使用示例**:
```javascript
const imageCount = processor.get_image_count();
console.log(`已添加 ${imageCount} 张图片`);

if (imageCount === 0) {
    console.log('请先添加图片');
}
```

### get_dimensions()

获取图片尺寸。

```javascript
const dimensions = processor.get_dimensions()
```

**返回值**: `[number, number]` - `[宽度, 高度]`

**使用示例**:
```javascript
const [width, height] = processor.get_dimensions();
console.log(`图片尺寸: ${width}×${height}`);

// 设置 Canvas 尺寸
canvas.width = width;
canvas.height = height;
```

### clear()

清除所有图片数据和处理结果。

```javascript
processor.clear()
```

**返回值**: `void`

**使用示例**:
```javascript
// 重置处理器
processor.clear();
console.log('已清除所有数据');

// 重新开始处理
processor.add_image(newImageData, width, height);
```

## 🔄 处理算法方法

### process_max_stack()

执行最大值堆叠处理。

```javascript
const result = processor.process_max_stack()
```

**返回值**: `Uint8Array` - RGBA 格式的处理结果

**算法说明**: 对每个像素位置，取所有图片中该位置的最大 RGB 值。

**使用示例**:
```javascript
try {
    const result = processor.process_max_stack();
    
    // 转换为 ImageData
    const [width, height] = processor.get_dimensions();
    const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
    
    // 显示结果
    ctx.putImageData(imageData, 0, 0);
    console.log('最大值堆叠完成');
} catch (error) {
    console.error('处理失败:', error);
}
```

### process_min_stack()

执行最小值堆叠处理。

```javascript
const result = processor.process_min_stack()
```

**返回值**: `Uint8Array` - RGBA 格式的处理结果

**算法说明**: 对每个像素位置，取所有图片中该位置的最小 RGB 值。

**使用示例**:
```javascript
const result = processor.process_min_stack();
const [width, height] = processor.get_dimensions();
const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
ctx.putImageData(imageData, 0, 0);
```

### process_average_blend()

执行平均值混合处理。

```javascript
const result = processor.process_average_blend()
```

**返回值**: `Uint8Array` - RGBA 格式的处理结果

**算法说明**: 计算所有图片对应像素的平均值。

**使用示例**:
```javascript
const result = processor.process_average_blend();
displayResult(result); // 自定义显示函数
```

### process_add_blend()

执行加法混合处理。

```javascript
const result = processor.process_add_blend()
```

**返回值**: `Uint8Array` - RGBA 格式的处理结果

**算法说明**: 将所有图片的像素值相加，限制在 255 以内。

**使用示例**:
```javascript
const result = processor.process_add_blend();
console.log('加法混合完成，结果长度:', result.length);
```

## 🎯 交互分析方法

### get_contributing_image()

获取指定位置像素的贡献图片编号。

```javascript
const imageIndex = processor.get_contributing_image(x, y)
```

**参数**:
- `x: number` - X 坐标（0-based）
- `y: number` - Y 坐标（0-based）

**返回值**: `number` - 贡献图片的索引（0-based）

**使用示例**:
```javascript
// 鼠标点击处理
canvas.addEventListener('click', (e) => {
    const rect = canvas.getBoundingClientRect();
    const x = Math.floor(e.clientX - rect.left);
    const y = Math.floor(e.clientY - rect.top);
    
    try {
        const contributingImage = processor.get_contributing_image(x, y);
        console.log(`位置 (${x}, ${y}) 的贡献图片: ${contributingImage + 1}`);
        
        // 高亮对应图片
        highlightImage(contributingImage);
    } catch (error) {
        console.error('获取贡献图片失败:', error);
    }
});
```

### get_pixel_rgb()

获取指定位置的 RGB 值。

```javascript
const rgb = processor.get_pixel_rgb(x, y)
```

**参数**:
- `x: number` - X 坐标
- `y: number` - Y 坐标

**返回值**: `[number, number, number]` - `[R, G, B]` 值

**使用示例**:
```javascript
// 显示像素信息
function showPixelInfo(x, y) {
    try {
        const [r, g, b] = processor.get_pixel_rgb(x, y);
        const contributingImage = processor.get_contributing_image(x, y);
        
        const info = `
            坐标: (${x}, ${y})
            RGB: (${r}, ${g}, ${b})
            贡献图片: ${contributingImage + 1}
        `;
        
        document.getElementById('pixelInfo').textContent = info;
    } catch (error) {
        console.error('获取像素信息失败:', error);
    }
}
```

### get_highlighted_image()

获取指定图片的高亮版本。

```javascript
const highlightedData = processor.get_highlighted_image(imageIndex, opacity)
```

**参数**:
- `imageIndex: number` - 图片索引（0-based）
- `opacity: number` - 高亮透明度（0.0-1.0）

**返回值**: `Uint8Array` - 高亮处理后的图片数据

**使用示例**:
```javascript
// 高亮显示贡献图片
function highlightContributingImage(x, y) {
    const contributingImage = processor.get_contributing_image(x, y);
    const highlightedData = processor.get_highlighted_image(contributingImage, 0.5);
    
    // 显示高亮结果
    const [width, height] = processor.get_dimensions();
    const imageData = new ImageData(new Uint8ClampedArray(highlightedData), width, height);
    ctx.putImageData(imageData, 0, 0);
    
    console.log(`高亮图片 ${contributingImage + 1}`);
}
```

## ⚙️ 配置方法

### 透明背景设置

#### set_transparent_background()

设置透明背景选项。

```javascript
processor.set_transparent_background(transparent)
```

**参数**:
- `transparent: boolean` - 是否启用透明背景

**使用示例**:
```javascript
// 启用透明背景
processor.set_transparent_background(true);

// 禁用透明背景
processor.set_transparent_background(false);
```

#### get_transparent_background()

获取透明背景设置。

```javascript
const isTransparent = processor.get_transparent_background()
```

**返回值**: `boolean` - 透明背景是否启用

### 抗锯齿设置

#### set_antialiasing()

设置抗锯齿参数。

```javascript
processor.set_antialiasing(enabled, strength)
```

**参数**:
- `enabled: boolean` - 是否启用抗锯齿
- `strength: number` - 抗锯齿强度（0.0-1.0）

**使用示例**:
```javascript
// 启用抗锯齿，中等强度
processor.set_antialiasing(true, 0.5);

// 禁用抗锯齿
processor.set_antialiasing(false, 0.0);

// 高强度抗锯齿
processor.set_antialiasing(true, 0.8);
```

#### get_antialiasing_enabled()

获取抗锯齿启用状态。

```javascript
const enabled = processor.get_antialiasing_enabled()
```

**返回值**: `boolean` - 抗锯齿是否启用

#### get_antialiasing_strength()

获取抗锯齿强度。

```javascript
const strength = processor.get_antialiasing_strength()
```

**返回值**: `number` - 抗锯齿强度（0.0-1.0）

## 💡 使用示例

### 完整的图片处理流程

```javascript
class ImageStackApp {
    constructor() {
        this.processor = null;
        this.images = [];
    }
    
    async init() {
        // 初始化 WASM
        await init();
        this.processor = new ImageStackProcessor();
        
        // 配置默认设置
        this.processor.set_transparent_background(true);
        this.processor.set_antialiasing(true, 0.5);
        
        console.log('应用初始化完成');
    }
    
    async loadImages(files) {
        this.images = [];
        this.processor.clear();
        
        for (const file of files) {
            const img = await this.loadImage(file);
            const imageData = this.getImageData(img);
            
            // 添加到处理器
            this.processor.add_image(
                imageData.data, 
                imageData.width, 
                imageData.height
            );
            
            this.images.push(img);
        }
        
        console.log(`加载了 ${this.images.length} 张图片`);
    }
    
    processImages(mode = 'max') {
        let result;
        
        switch (mode) {
            case 'max':
                result = this.processor.process_max_stack();
                break;
            case 'min':
                result = this.processor.process_min_stack();
                break;
            case 'average':
                result = this.processor.process_average_blend();
                break;
            case 'add':
                result = this.processor.process_add_blend();
                break;
            default:
                throw new Error('未知的处理模式');
        }
        
        return this.displayResult(result);
    }
    
    displayResult(result) {
        const [width, height] = this.processor.get_dimensions();
        const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
        
        const canvas = document.getElementById('resultCanvas');
        canvas.width = width;
        canvas.height = height;
        
        const ctx = canvas.getContext('2d');
        ctx.putImageData(imageData, 0, 0);
        
        return imageData;
    }
    
    handleCanvasClick(e) {
        const canvas = e.target;
        const rect = canvas.getBoundingClientRect();
        const x = Math.floor(e.clientX - rect.left);
        const y = Math.floor(e.clientY - rect.top);
        
        // 获取贡献图片
        const contributingImage = this.processor.get_contributing_image(x, y);
        const [r, g, b] = this.processor.get_pixel_rgb(x, y);
        
        console.log(`点击位置: (${x}, ${y})`);
        console.log(`RGB: (${r}, ${g}, ${b})`);
        console.log(`贡献图片: ${contributingImage + 1}`);
        
        // 显示高亮版本
        const highlightedData = this.processor.get_highlighted_image(contributingImage, 0.6);
        const [width, height] = this.processor.get_dimensions();
        const imageData = new ImageData(new Uint8ClampedArray(highlightedData), width, height);
        
        const ctx = canvas.getContext('2d');
        ctx.putImageData(imageData, 0, 0);
    }
    
    // 辅助方法
    loadImage(file) {
        return new Promise((resolve, reject) => {
            const img = new Image();
            img.onload = () => resolve(img);
            img.onerror = reject;
            img.src = URL.createObjectURL(file);
        });
    }
    
    getImageData(img) {
        const canvas = document.createElement('canvas');
        canvas.width = img.naturalWidth;
        canvas.height = img.naturalHeight;
        
        const ctx = canvas.getContext('2d');
        ctx.drawImage(img, 0, 0);
        
        return ctx.getImageData(0, 0, canvas.width, canvas.height);
    }
}

// 使用示例
const app = new ImageStackApp();
app.init().then(() => {
    console.log('应用就绪');
});
```

### 实时参数调整

```javascript
// 抗锯齿控制
document.getElementById('antialiasingEnabled').addEventListener('change', (e) => {
    const enabled = e.target.checked;
    const strength = parseFloat(document.getElementById('antialiasingStrength').value);
    
    processor.set_antialiasing(enabled, strength);
    
    // 重新处理
    if (processor.get_image_count() > 0) {
        reprocessImages();
    }
});

document.getElementById('antialiasingStrength').addEventListener('input', (e) => {
    const strength = parseFloat(e.target.value);
    const enabled = processor.get_antialiasing_enabled();
    
    processor.set_antialiasing(enabled, strength);
    document.getElementById('strengthValue').textContent = strength.toFixed(1);
    
    // 防抖重新处理
    clearTimeout(reprocessTimeout);
    reprocessTimeout = setTimeout(reprocessImages, 300);
});

// 透明背景控制
document.getElementById('transparentBg').addEventListener('change', (e) => {
    processor.set_transparent_background(e.target.checked);
    reprocessImages();
});
```

## ❌ 错误处理

### 常见错误类型

```javascript
try {
    processor.add_image(imageData, width, height);
} catch (error) {
    if (error.message.includes('Invalid image data length')) {
        console.error('图片数据长度不正确');
    } else if (error.message.includes('dimensions')) {
        console.error('图片尺寸不匹配');
    } else {
        console.error('未知错误:', error);
    }
}
```

### 错误处理最佳实践

```javascript
class SafeImageProcessor {
    constructor() {
        this.processor = null;
        this.isReady = false;
    }
    
    async init() {
        try {
            await init();
            this.processor = new ImageStackProcessor();
            this.isReady = true;
            return true;
        } catch (error) {
            console.error('WASM 初始化失败:', error);
            return false;
        }
    }
    
    safeAddImage(imageData, width, height) {
        if (!this.isReady) {
            throw new Error('处理器未初始化');
        }
        
        // 验证参数
        if (!imageData || width <= 0 || height <= 0) {
            throw new Error('无效的图片参数');
        }
        
        const expectedLength = width * height * 4;
        if (imageData.length !== expectedLength) {
            throw new Error(`图片数据长度错误，期望 ${expectedLength}，实际 ${imageData.length}`);
        }
        
        try {
            this.processor.add_image(imageData, width, height);
            return true;
        } catch (error) {
            console.error('添加图片失败:', error);
            return false;
        }
    }
    
    safeProcess(mode) {
        if (!this.isReady) {
            throw new Error('处理器未初始化');
        }
        
        if (this.processor.get_image_count() === 0) {
            throw new Error('没有图片可处理');
        }
        
        try {
            switch (mode) {
                case 'max': return this.processor.process_max_stack();
                case 'min': return this.processor.process_min_stack();
                case 'average': return this.processor.process_average_blend();
                case 'add': return this.processor.process_add_blend();
                default: throw new Error('未知的处理模式');
            }
        } catch (error) {
            console.error('处理失败:', error);
            throw error;
        }
    }
}
```

## 📊 性能建议

### 最佳实践

1. **批量添加图片**: 一次性添加所有图片，避免频繁调用
2. **合理使用抗锯齿**: 根据需求调整强度，避免不必要的性能损失
3. **及时清理**: 处理完成后调用 `clear()` 释放内存
4. **错误处理**: 始终使用 try-catch 包装 WASM 调用

### 性能监控

```javascript
function measurePerformance(processor, mode) {
    const startTime = performance.now();
    const startMemory = performance.memory?.usedJSHeapSize || 0;
    
    const result = processor.safeProcess(mode);
    
    const endTime = performance.now();
    const endMemory = performance.memory?.usedJSHeapSize || 0;
    
    console.log({
        mode,
        processingTime: `${(endTime - startTime).toFixed(2)}ms`,
        memoryUsed: `${((endMemory - startMemory) / 1024 / 1024).toFixed(2)}MB`,
        imageCount: processor.get_image_count(),
        dimensions: processor.get_dimensions()
    });
    
    return result;
}
```

## 🔧 高级用法

### 批量处理多组图片

```javascript
class BatchProcessor {
    constructor() {
        this.processor = new ImageStackProcessor();
        this.results = [];
    }

    async processBatch(imageSets, mode = 'max') {
        this.results = [];

        for (let i = 0; i < imageSets.length; i++) {
            const imageSet = imageSets[i];
            console.log(`处理第 ${i + 1} 组图片...`);

            // 清除上一组的数据
            this.processor.clear();

            // 添加当前组的图片
            for (const imageData of imageSet) {
                this.processor.add_image(imageData.data, imageData.width, imageData.height);
            }

            // 处理并保存结果
            const result = this.processor.safeProcess(mode);
            this.results.push({
                index: i,
                result: result,
                dimensions: this.processor.get_dimensions(),
                imageCount: this.processor.get_image_count()
            });
        }

        return this.results;
    }
}
```

### 自定义混合算法

```javascript
// 扩展处理器以支持自定义算法
class ExtendedProcessor {
    constructor() {
        this.wasmProcessor = new ImageStackProcessor();
    }

    // 自定义加权平均
    customWeightedAverage(weights) {
        if (weights.length !== this.wasmProcessor.get_image_count()) {
            throw new Error('权重数量与图片数量不匹配');
        }

        // 获取所有原始图片数据
        const imageCount = this.wasmProcessor.get_image_count();
        const [width, height] = this.wasmProcessor.get_dimensions();
        const pixelCount = width * height;

        // 这里需要访问原始图片数据，实际实现可能需要在 Rust 端添加相应方法
        console.log('执行自定义加权平均，权重:', weights);

        // 暂时使用标准平均值作为示例
        return this.wasmProcessor.process_average_blend();
    }

    // 条件混合：根据像素亮度选择不同的混合模式
    conditionalBlend(brightnessThreshold = 128) {
        const maxResult = this.wasmProcessor.process_max_stack();
        const minResult = this.wasmProcessor.process_min_stack();
        const [width, height] = this.wasmProcessor.get_dimensions();

        const result = new Uint8Array(maxResult.length);

        for (let i = 0; i < maxResult.length; i += 4) {
            // 计算亮度
            const brightness = (maxResult[i] * 0.299 + maxResult[i + 1] * 0.587 + maxResult[i + 2] * 0.114);

            if (brightness > brightnessThreshold) {
                // 亮区域使用最小值
                result[i] = minResult[i];
                result[i + 1] = minResult[i + 1];
                result[i + 2] = minResult[i + 2];
                result[i + 3] = minResult[i + 3];
            } else {
                // 暗区域使用最大值
                result[i] = maxResult[i];
                result[i + 1] = maxResult[i + 1];
                result[i + 2] = maxResult[i + 2];
                result[i + 3] = maxResult[i + 3];
            }
        }

        return result;
    }
}
```

### 实时预览系统

```javascript
class RealTimePreview {
    constructor(canvasId) {
        this.canvas = document.getElementById(canvasId);
        this.ctx = this.canvas.getContext('2d');
        this.processor = new ImageStackProcessor();
        this.previewMode = 'max';
        this.isProcessing = false;
    }

    async addImageWithPreview(imageData, width, height) {
        // 添加图片
        this.processor.add_image(imageData, width, height);

        // 自动更新预览
        await this.updatePreview();
    }

    async updatePreview() {
        if (this.isProcessing) return;

        this.isProcessing = true;

        try {
            // 使用 requestAnimationFrame 确保流畅性
            requestAnimationFrame(() => {
                const result = this.processor.safeProcess(this.previewMode);
                this.displayResult(result);
                this.isProcessing = false;
            });
        } catch (error) {
            console.error('预览更新失败:', error);
            this.isProcessing = false;
        }
    }

    setPreviewMode(mode) {
        this.previewMode = mode;
        this.updatePreview();
    }

    displayResult(result) {
        const [width, height] = this.processor.get_dimensions();
        this.canvas.width = width;
        this.canvas.height = height;

        const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
        this.ctx.putImageData(imageData, 0, 0);
    }
}
```

## 🎨 UI 集成示例

### React 组件集成

```jsx
import React, { useEffect, useRef, useState } from 'react';
import init, { ImageStackProcessor } from './pkg/image_stack_wasm.js';

const ImageStackComponent = () => {
    const canvasRef = useRef(null);
    const [processor, setProcessor] = useState(null);
    const [isReady, setIsReady] = useState(false);
    const [images, setImages] = useState([]);
    const [mode, setMode] = useState('max');
    const [antialiasing, setAntialiasing] = useState({ enabled: true, strength: 0.5 });

    useEffect(() => {
        const initWasm = async () => {
            try {
                await init();
                const proc = new ImageStackProcessor();
                proc.set_antialiasing(antialiasing.enabled, antialiasing.strength);
                setProcessor(proc);
                setIsReady(true);
            } catch (error) {
                console.error('WASM 初始化失败:', error);
            }
        };

        initWasm();
    }, []);

    const handleFileUpload = async (event) => {
        const files = Array.from(event.target.files);
        const loadedImages = [];

        processor.clear();

        for (const file of files) {
            const img = await loadImage(file);
            const imageData = getImageData(img);

            processor.add_image(imageData.data, imageData.width, imageData.height);
            loadedImages.push(img);
        }

        setImages(loadedImages);
        processImages();
    };

    const processImages = () => {
        if (!processor || images.length === 0) return;

        try {
            let result;
            switch (mode) {
                case 'max': result = processor.process_max_stack(); break;
                case 'min': result = processor.process_min_stack(); break;
                case 'average': result = processor.process_average_blend(); break;
                case 'add': result = processor.process_add_blend(); break;
            }

            displayResult(result);
        } catch (error) {
            console.error('处理失败:', error);
        }
    };

    const displayResult = (result) => {
        const canvas = canvasRef.current;
        const ctx = canvas.getContext('2d');
        const [width, height] = processor.get_dimensions();

        canvas.width = width;
        canvas.height = height;

        const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
        ctx.putImageData(imageData, 0, 0);
    };

    const handleCanvasClick = (event) => {
        const canvas = canvasRef.current;
        const rect = canvas.getBoundingClientRect();
        const x = Math.floor(event.clientX - rect.left);
        const y = Math.floor(event.clientY - rect.top);

        try {
            const contributingImage = processor.get_contributing_image(x, y);
            const [r, g, b] = processor.get_pixel_rgb(x, y);

            console.log(`点击位置: (${x}, ${y}), RGB: (${r}, ${g}, ${b}), 贡献图片: ${contributingImage + 1}`);

            // 显示高亮版本
            const highlightedData = processor.get_highlighted_image(contributingImage, 0.6);
            displayResult(highlightedData);
        } catch (error) {
            console.error('点击处理失败:', error);
        }
    };

    const updateAntialiasing = (enabled, strength) => {
        setAntialiasing({ enabled, strength });
        if (processor) {
            processor.set_antialiasing(enabled, strength);
            if (images.length > 0) {
                processImages();
            }
        }
    };

    // 辅助函数
    const loadImage = (file) => {
        return new Promise((resolve, reject) => {
            const img = new Image();
            img.onload = () => resolve(img);
            img.onerror = reject;
            img.src = URL.createObjectURL(file);
        });
    };

    const getImageData = (img) => {
        const canvas = document.createElement('canvas');
        canvas.width = img.naturalWidth;
        canvas.height = img.naturalHeight;
        const ctx = canvas.getContext('2d');
        ctx.drawImage(img, 0, 0);
        return ctx.getImageData(0, 0, canvas.width, canvas.height);
    };

    if (!isReady) {
        return <div>加载 WASM 模块中...</div>;
    }

    return (
        <div className="image-stack-component">
            <div className="controls">
                <input
                    type="file"
                    multiple
                    accept="image/*"
                    onChange={handleFileUpload}
                />

                <select value={mode} onChange={(e) => { setMode(e.target.value); processImages(); }}>
                    <option value="max">最大值堆叠</option>
                    <option value="min">最小值堆叠</option>
                    <option value="average">平均值混合</option>
                    <option value="add">加法混合</option>
                </select>

                <label>
                    <input
                        type="checkbox"
                        checked={antialiasing.enabled}
                        onChange={(e) => updateAntialiasing(e.target.checked, antialiasing.strength)}
                    />
                    抗锯齿
                </label>

                <input
                    type="range"
                    min="0"
                    max="1"
                    step="0.1"
                    value={antialiasing.strength}
                    onChange={(e) => updateAntialiasing(antialiasing.enabled, parseFloat(e.target.value))}
                    disabled={!antialiasing.enabled}
                />
            </div>

            <canvas
                ref={canvasRef}
                onClick={handleCanvasClick}
                style={{ border: '1px solid #ccc', cursor: 'crosshair' }}
            />

            <div className="info">
                已加载 {images.length} 张图片
            </div>
        </div>
    );
};

export default ImageStackComponent;
```

### Vue 组件集成

```vue
<template>
  <div class="image-stack-processor">
    <div v-if="!isReady" class="loading">
      加载 WASM 模块中...
    </div>

    <div v-else class="processor-content">
      <div class="controls">
        <input
          type="file"
          multiple
          accept="image/*"
          @change="handleFileUpload"
          ref="fileInput"
        />

        <select v-model="selectedMode" @change="processImages">
          <option value="max">最大值堆叠</option>
          <option value="min">最小值堆叠</option>
          <option value="average">平均值混合</option>
          <option value="add">加法混合</option>
        </select>

        <label>
          <input
            type="checkbox"
            v-model="antialiasingEnabled"
            @change="updateAntialiasing"
          />
          抗锯齿
        </label>

        <input
          type="range"
          min="0"
          max="1"
          step="0.1"
          v-model="antialiasingStrength"
          @input="updateAntialiasing"
          :disabled="!antialiasingEnabled"
        />

        <button @click="clearAll">清除</button>
      </div>

      <canvas
        ref="canvas"
        @click="handleCanvasClick"
        @mousemove="handleMouseMove"
        @mouseleave="hidePixelInfo"
        class="result-canvas"
      ></canvas>

      <div v-if="pixelInfo" class="pixel-info" :style="pixelInfoStyle">
        坐标: ({{ pixelInfo.x }}, {{ pixelInfo.y }})<br>
        RGB: ({{ pixelInfo.r }}, {{ pixelInfo.g }}, {{ pixelInfo.b }})<br>
        贡献图片: {{ pixelInfo.contributingImage + 1 }}
      </div>

      <div class="status">
        已加载 {{ imageCount }} 张图片
        <span v-if="processingTime"> | 处理时间: {{ processingTime }}ms</span>
      </div>
    </div>
  </div>
</template>

<script>
import init, { ImageStackProcessor } from './pkg/image_stack_wasm.js';

export default {
  name: 'ImageStackProcessor',
  data() {
    return {
      processor: null,
      isReady: false,
      imageCount: 0,
      selectedMode: 'max',
      antialiasingEnabled: true,
      antialiasingStrength: 0.5,
      pixelInfo: null,
      pixelInfoStyle: {},
      processingTime: null
    };
  },

  async mounted() {
    try {
      await init();
      this.processor = new ImageStackProcessor();
      this.processor.set_antialiasing(this.antialiasingEnabled, this.antialiasingStrength);
      this.isReady = true;
    } catch (error) {
      console.error('WASM 初始化失败:', error);
    }
  },

  methods: {
    async handleFileUpload(event) {
      const files = Array.from(event.target.files);
      if (files.length === 0) return;

      this.processor.clear();
      this.imageCount = 0;

      for (const file of files) {
        const img = await this.loadImage(file);
        const imageData = this.getImageData(img);

        this.processor.add_image(imageData.data, imageData.width, imageData.height);
        this.imageCount++;
      }

      this.processImages();
    },

    processImages() {
      if (this.imageCount === 0) return;

      const startTime = performance.now();

      try {
        let result;
        switch (this.selectedMode) {
          case 'max': result = this.processor.process_max_stack(); break;
          case 'min': result = this.processor.process_min_stack(); break;
          case 'average': result = this.processor.process_average_blend(); break;
          case 'add': result = this.processor.process_add_blend(); break;
        }

        this.displayResult(result);
        this.processingTime = Math.round(performance.now() - startTime);
      } catch (error) {
        console.error('处理失败:', error);
      }
    },

    displayResult(result) {
      const canvas = this.$refs.canvas;
      const ctx = canvas.getContext('2d');
      const [width, height] = this.processor.get_dimensions();

      canvas.width = width;
      canvas.height = height;

      const imageData = new ImageData(new Uint8ClampedArray(result), width, height);
      ctx.putImageData(imageData, 0, 0);
    },

    handleCanvasClick(event) {
      const canvas = this.$refs.canvas;
      const rect = canvas.getBoundingClientRect();
      const x = Math.floor(event.clientX - rect.left);
      const y = Math.floor(event.clientY - rect.top);

      try {
        const contributingImage = this.processor.get_contributing_image(x, y);
        const highlightedData = this.processor.get_highlighted_image(contributingImage, 0.6);
        this.displayResult(highlightedData);
      } catch (error) {
        console.error('点击处理失败:', error);
      }
    },

    handleMouseMove(event) {
      const canvas = this.$refs.canvas;
      const rect = canvas.getBoundingClientRect();
      const x = Math.floor(event.clientX - rect.left);
      const y = Math.floor(event.clientY - rect.top);

      try {
        const [r, g, b] = this.processor.get_pixel_rgb(x, y);
        const contributingImage = this.processor.get_contributing_image(x, y);

        this.pixelInfo = { x, y, r, g, b, contributingImage };
        this.pixelInfoStyle = {
          left: (event.clientX + 10) + 'px',
          top: (event.clientY - 60) + 'px'
        };
      } catch (error) {
        this.hidePixelInfo();
      }
    },

    hidePixelInfo() {
      this.pixelInfo = null;
    },

    updateAntialiasing() {
      this.processor.set_antialiasing(this.antialiasingEnabled, this.antialiasingStrength);
      if (this.imageCount > 0) {
        this.processImages();
      }
    },

    clearAll() {
      this.processor.clear();
      this.imageCount = 0;
      this.processingTime = null;
      this.hidePixelInfo();

      const canvas = this.$refs.canvas;
      const ctx = canvas.getContext('2d');
      ctx.clearRect(0, 0, canvas.width, canvas.height);

      this.$refs.fileInput.value = '';
    },

    // 辅助方法
    loadImage(file) {
      return new Promise((resolve, reject) => {
        const img = new Image();
        img.onload = () => resolve(img);
        img.onerror = reject;
        img.src = URL.createObjectURL(file);
      });
    },

    getImageData(img) {
      const canvas = document.createElement('canvas');
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      const ctx = canvas.getContext('2d');
      ctx.drawImage(img, 0, 0);
      return ctx.getImageData(0, 0, canvas.width, canvas.height);
    }
  }
};
</script>

<style scoped>
.image-stack-processor {
  max-width: 800px;
  margin: 0 auto;
  padding: 20px;
}

.loading {
  text-align: center;
  padding: 50px;
  font-size: 18px;
}

.controls {
  display: flex;
  gap: 15px;
  align-items: center;
  margin-bottom: 20px;
  flex-wrap: wrap;
}

.result-canvas {
  border: 2px solid #ddd;
  border-radius: 8px;
  cursor: crosshair;
  max-width: 100%;
}

.pixel-info {
  position: fixed;
  background: rgba(0, 0, 0, 0.8);
  color: white;
  padding: 8px 12px;
  border-radius: 4px;
  font-size: 12px;
  font-family: monospace;
  pointer-events: none;
  z-index: 1000;
}

.status {
  margin-top: 15px;
  padding: 10px;
  background: #f5f5f5;
  border-radius: 4px;
  font-size: 14px;
}
</style>
```

## 📚 参考资料

### 类型定义 (TypeScript)

```typescript
// types/wasm.d.ts
declare module './pkg/image_stack_wasm.js' {
  export default function init(): Promise<void>;

  export class ImageStackProcessor {
    constructor();

    // 图片管理
    add_image(imageData: Uint8Array, width: number, height: number): void;
    get_image_count(): number;
    get_dimensions(): [number, number];
    clear(): void;

    // 处理算法
    process_max_stack(): Uint8Array;
    process_min_stack(): Uint8Array;
    process_average_blend(): Uint8Array;
    process_add_blend(): Uint8Array;

    // 交互分析
    get_contributing_image(x: number, y: number): number;
    get_pixel_rgb(x: number, y: number): [number, number, number];
    get_highlighted_image(imageIndex: number, opacity: number): Uint8Array;

    // 配置
    set_transparent_background(transparent: boolean): void;
    get_transparent_background(): boolean;
    set_antialiasing(enabled: boolean, strength: number): void;
    get_antialiasing_enabled(): boolean;
    get_antialiasing_strength(): number;
  }
}
```

### 常用工具函数

```javascript
// utils/imageUtils.js
export class ImageUtils {
  static async loadImageFromFile(file) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = reject;
      img.src = URL.createObjectURL(file);
    });
  }

  static getImageDataFromImage(img) {
    const canvas = document.createElement('canvas');
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    const ctx = canvas.getContext('2d');
    ctx.drawImage(img, 0, 0);
    return ctx.getImageData(0, 0, canvas.width, canvas.height);
  }

  static displayImageDataOnCanvas(imageData, canvas) {
    const ctx = canvas.getContext('2d');
    canvas.width = imageData.width;
    canvas.height = imageData.height;
    ctx.putImageData(imageData, 0, 0);
  }

  static downloadCanvasAsImage(canvas, filename = 'result.png') {
    canvas.toBlob((blob) => {
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
    }, 'image/png');
  }

  static rgbToHex(r, g, b) {
    return "#" + ((1 << 24) + (r << 16) + (g << 8) + b).toString(16).slice(1);
  }

  static calculateLuminance(r, g, b) {
    return 0.299 * r + 0.587 * g + 0.114 * b;
  }
}
```

---

**版本**: 1.0.0
**最后更新**: 2025年8月10日
**作者**: Augment Agent
