# 🚀 Astro 项目集成指南

将 Rust WASM 图片堆叠处理器集成到 Astro 项目中的完整指南。

## 📋 集成步骤

### 1. 准备 Astro 项目

```bash
# 创建新的 Astro 项目
npm create astro@latest my-image-processor
cd my-image-processor

# 或在现有项目中继续
```

### 2. 复制 WASM 文件

```bash
# 将构建好的 WASM 文件复制到 Astro 项目
mkdir -p public/wasm
cp -r pkg/* public/wasm/

# 或者创建符号链接
ln -s /path/to/your/wasm/pkg public/wasm
```

### 3. 安装必要依赖

```bash
# 安装 TypeScript 支持 (可选)
npm install -D typescript @types/node

# 安装 Vite 插件支持 WASM (如果需要)
npm install -D vite-plugin-wasm vite-plugin-top-level-await
```

### 4. 配置 Astro

更新 `astro.config.mjs`:

```javascript
import { defineConfig } from 'astro/config';

export default defineConfig({
  vite: {
    plugins: [
      // 如果需要在构建时处理 WASM
      // wasmPlugin(),
    ],
    server: {
      fs: {
        allow: ['..']
      }
    },
    optimizeDeps: {
      exclude: ['image-stack-wasm']
    }
  },
  // 确保 WASM 文件被正确处理
  build: {
    rollupOptions: {
      external: ['image-stack-wasm']
    }
  }
});
```

## 📁 项目结构

```
my-image-processor/
├── src/
│   ├── components/
│   │   ├── ImageProcessor.astro
│   │   └── WasmLoader.astro
│   ├── pages/
│   │   └── index.astro
│   └── scripts/
│       └── wasm-processor.ts
├── public/
│   └── wasm/
│       ├── image_stack_wasm.js
│       ├── image_stack_wasm_bg.wasm
│       └── package.json
└── astro.config.mjs
```

## 🧩 创建组件

### 1. WASM 加载器组件

创建 `src/components/WasmLoader.astro`:

```astro
---
// WasmLoader.astro
---

<script>
  // WASM 模块加载器
  class WasmLoader {
    static instance = null;
    static wasmModule = null;
    static ImageStackProcessor = null;

    static async init() {
      if (this.instance) return this.instance;
      
      try {
        // 动态导入 WASM 模块
        const wasmModule = await import('/wasm/image_stack_wasm.js');
        await wasmModule.default();
        
        this.wasmModule = wasmModule;
        this.ImageStackProcessor = wasmModule.ImageStackProcessor;
        this.instance = new this.ImageStackProcessor();
        
        console.log('✅ WASM 模块加载成功');
        return this.instance;
      } catch (error) {
        console.error('❌ WASM 模块加载失败:', error);
        throw error;
      }
    }

    static getInstance() {
      return this.instance;
    }

    static getProcessor() {
      return this.ImageStackProcessor;
    }
  }

  // 全局暴露
  window.WasmLoader = WasmLoader;
</script>
```

### 2. 图片处理器组件

创建 `src/components/ImageProcessor.astro`:

```astro
---
// ImageProcessor.astro
---

<div class="image-processor">
  <div class="controls">
    <div class="file-input-group">
      <label for="imageFiles">选择图片文件:</label>
      <input type="file" id="imageFiles" multiple accept="image/*">
      <div class="file-list" id="fileList">请选择图片文件...</div>
    </div>
    
    <div class="control-row">
      <select id="blendMode">
        <option value="max">最大值堆叠</option>
        <option value="min">最小值堆叠</option>
        <option value="average">平均值混合</option>
        <option value="add">加法混合</option>
      </select>
      
      <button id="processBtn" disabled>🚀 开始处理</button>
      <button id="downloadBtn" disabled>💾 下载结果</button>
      <button id="clearBtn">🔄 清除</button>
    </div>
  </div>
  
  <div id="status" class="status info">🔧 正在加载 WASM 模块...</div>
  
  <div class="canvas-grid">
    <div class="canvas-section">
      <h3>📷 原始图片预览</h3>
      <canvas id="previewCanvas" width="456" height="195"></canvas>
      <div class="canvas-info" id="previewInfo">等待加载图片...</div>
    </div>
    
    <div class="canvas-section">
      <h3>✨ 处理结果 (可交互)</h3>
      <canvas id="resultCanvas" width="456" height="195"></canvas>
      <div class="pixel-info" id="pixelInfo"></div>
      <div class="canvas-info" id="resultInfo">等待处理...</div>
    </div>
  </div>
</div>

<style>
  .image-processor {
    max-width: 1200px;
    margin: 0 auto;
    padding: 20px;
  }
  
  .controls {
    background: #f8f9fa;
    padding: 20px;
    border-radius: 8px;
    margin-bottom: 20px;
  }
  
  .file-input-group {
    margin-bottom: 15px;
  }
  
  .control-row {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
  }
  
  select, button, input[type="file"] {
    padding: 8px 12px;
    border: 2px solid #ddd;
    border-radius: 6px;
    font-size: 14px;
  }
  
  button {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    border: none;
    cursor: pointer;
    font-weight: 600;
    transition: all 0.3s ease;
  }
  
  button:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 5px 15px rgba(0,0,0,0.2);
  }
  
  button:disabled {
    background: #ccc;
    cursor: not-allowed;
    transform: none;
  }
  
  .status {
    margin: 15px 0;
    padding: 12px;
    border-radius: 6px;
    font-weight: 500;
  }
  
  .status.info { background: #d1ecf1; color: #0c5460; }
  .status.success { background: #d4edda; color: #155724; }
  .status.error { background: #f8d7da; color: #721c24; }
  
  .canvas-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
    gap: 25px;
  }
  
  .canvas-section {
    background: #f8f9fa;
    padding: 20px;
    border-radius: 8px;
    text-align: center;
  }
  
  canvas {
    border: 3px solid #ddd;
    border-radius: 8px;
    max-width: 100%;
    cursor: crosshair;
  }
  
  canvas:hover {
    border-color: #667eea;
  }
  
  .canvas-info {
    margin-top: 10px;
    padding: 8px;
    background: white;
    border-radius: 5px;
    font-size: 13px;
    color: #666;
  }
  
  .pixel-info {
    background: rgba(0,0,0,0.8);
    color: white;
    padding: 8px 12px;
    border-radius: 6px;
    font-size: 12px;
    position: absolute;
    pointer-events: none;
    z-index: 1000;
    display: none;
    font-family: monospace;
  }
  
  .file-list {
    margin-top: 10px;
    padding: 10px;
    background: white;
    border-radius: 5px;
    font-size: 12px;
    border: 1px solid #ddd;
  }
</style>

<script>
  import { WasmImageProcessor } from '../scripts/wasm-processor';
  
  // 等待 DOM 加载完成
  document.addEventListener('DOMContentLoaded', async () => {
    try {
      const processor = new WasmImageProcessor();
      await processor.init();
    } catch (error) {
      console.error('初始化失败:', error);
      document.getElementById('status').textContent = '❌ 初始化失败: ' + error.message;
      document.getElementById('status').className = 'status error';
    }
  });
</script>
```

## 📜 TypeScript 处理脚本

创建 `src/scripts/wasm-processor.ts`:

```typescript
// src/scripts/wasm-processor.ts

interface WasmModule {
  default: () => Promise<void>;
  ImageStackProcessor: new () => any;
}

interface ImageData {
  element: HTMLImageElement;
  width: number;
  height: number;
}

export class WasmImageProcessor {
  private wasmProcessor: any = null;
  private images: Array<{ file: File; imageData: ImageData; element: HTMLImageElement }> = [];
  private isWasmReady = false;
  
  // DOM 元素
  private previewCanvas!: HTMLCanvasElement;
  private resultCanvas!: HTMLCanvasElement;
  private previewCtx!: CanvasRenderingContext2D;
  private resultCtx!: CanvasRenderingContext2D;
  private pixelInfo!: HTMLElement;
  
  // 控制元素
  private imageFiles!: HTMLInputElement;
  private processBtn!: HTMLButtonElement;
  private downloadBtn!: HTMLButtonElement;
  private clearBtn!: HTMLButtonElement;
  private blendModeSelect!: HTMLSelectElement;
  private status!: HTMLElement;

  async init() {
    try {
      // 初始化 WASM 模块
      const wasmModule: WasmModule = await import('/wasm/image_stack_wasm.js');
      await wasmModule.default();
      
      this.wasmProcessor = new wasmModule.ImageStackProcessor();
      this.isWasmReady = true;
      
      this.initializeDOM();
      this.setupEventListeners();
      
      this.updateStatus('🦀 WASM 模块已加载，请选择图片文件', 'success');
    } catch (error) {
      this.updateStatus(`❌ WASM 模块加载失败: ${error}`, 'error');
      throw error;
    }
  }

  private initializeDOM() {
    this.previewCanvas = document.getElementById('previewCanvas') as HTMLCanvasElement;
    this.resultCanvas = document.getElementById('resultCanvas') as HTMLCanvasElement;
    this.previewCtx = this.previewCanvas.getContext('2d')!;
    this.resultCtx = this.resultCanvas.getContext('2d')!;
    this.pixelInfo = document.getElementById('pixelInfo')!;
    
    this.imageFiles = document.getElementById('imageFiles') as HTMLInputElement;
    this.processBtn = document.getElementById('processBtn') as HTMLButtonElement;
    this.downloadBtn = document.getElementById('downloadBtn') as HTMLButtonElement;
    this.clearBtn = document.getElementById('clearBtn') as HTMLButtonElement;
    this.blendModeSelect = document.getElementById('blendMode') as HTMLSelectElement;
    this.status = document.getElementById('status')!;
  }

  private setupEventListeners() {
    this.imageFiles.addEventListener('change', (e) => this.handleFileSelection(e));
    this.processBtn.addEventListener('click', () => this.startProcessing());
    this.downloadBtn.addEventListener('click', () => this.downloadResult());
    this.clearBtn.addEventListener('click', () => this.clearAll());
    
    // 结果画布交互
    this.resultCanvas.addEventListener('mousemove', (e) => this.handleMouseMove(e));
    this.resultCanvas.addEventListener('mouseleave', () => this.handleMouseLeave());
    this.resultCanvas.addEventListener('click', (e) => this.handleClick(e));
    this.resultCanvas.addEventListener('dblclick', () => this.clearHighlight());
  }

  private async handleFileSelection(e: Event) {
    const target = e.target as HTMLInputElement;
    const files = Array.from(target.files || []);
    if (files.length === 0) return;

    this.updateStatus('📥 正在加载图片...', 'info');
    this.images = [];

    try {
      for (const file of files) {
        const imageData = await this.loadImageFile(file);
        this.images.push({ file, imageData, element: imageData.element });
        
        // 添加到 WASM 处理器
        const canvas = document.createElement('canvas');
        canvas.width = imageData.element.naturalWidth;
        canvas.height = imageData.element.naturalHeight;
        const ctx = canvas.getContext('2d')!;
        ctx.drawImage(imageData.element, 0, 0);
        
        const imgData = ctx.getImageData(0, 0, canvas.width, canvas.height);
        this.wasmProcessor.add_image(imgData.data, canvas.width, canvas.height);
      }
      
      this.updateFileList();
      this.showPreview();
      this.processBtn.disabled = false;
      this.updateStatus(`✅ 成功加载 ${files.length} 张图片`, 'success');
      
    } catch (error) {
      this.updateStatus(`❌ 加载图片失败: ${error}`, 'error');
    }
  }

  private loadImageFile(file: File): Promise<ImageData> {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => {
        resolve({
          element: img,
          width: img.naturalWidth,
          height: img.naturalHeight
        });
      };
      img.onerror = () => reject(new Error(`Failed to load ${file.name}`));
      img.src = URL.createObjectURL(file);
    });
  }

  private updateFileList() {
    const fileList = document.getElementById('fileList')!;
    if (this.images.length === 0) {
      fileList.textContent = '请选择图片文件...';
    } else {
      fileList.innerHTML = this.images.map((img, index) => 
        `${index + 1}. ${img.file.name} (${img.imageData.width}×${img.imageData.height})`
      ).join('<br>');
    }
  }

  private showPreview() {
    if (this.images.length === 0) return;
    
    let currentIndex = 0;
    const showImage = () => {
      const img = this.images[currentIndex];
      this.previewCtx.clearRect(0, 0, this.previewCanvas.width, this.previewCanvas.height);
      this.previewCtx.drawImage(img.element, 0, 0, this.previewCanvas.width, this.previewCanvas.height);
      
      document.getElementById('previewInfo')!.textContent = 
        `图片 ${currentIndex + 1}/${this.images.length} - ${img.file.name}`;
    };
    
    showImage();
    
    // 自动轮播
    const interval = setInterval(() => {
      currentIndex = (currentIndex + 1) % this.images.length;
      showImage();
    }, 2000);
    
    setTimeout(() => {
      clearInterval(interval);
      document.getElementById('previewInfo')!.textContent = 
        `预览完成 - ${this.images.length} 张图片已就绪`;
    }, 10000);
  }

  private async startProcessing() {
    if (!this.isWasmReady || this.images.length === 0) return;
    
    this.processBtn.disabled = true;
    this.downloadBtn.disabled = true;
    
    const blendMode = this.blendModeSelect.value;
    const startTime = performance.now();
    
    this.updateStatus(`🔄 正在处理 ${this.getBlendModeText(blendMode)}...`, 'info');
    
    try {
      let resultData;
      
      switch (blendMode) {
        case 'max':
          resultData = this.wasmProcessor.process_max_stack();
          break;
        case 'min':
          resultData = this.wasmProcessor.process_min_stack();
          break;
        case 'average':
          resultData = this.wasmProcessor.process_average_blend();
          break;
        case 'add':
          resultData = this.wasmProcessor.process_add_blend();
          break;
        default:
          throw new Error('Unknown blend mode');
      }
      
      const endTime = performance.now();
      const processingTime = Math.round(endTime - startTime);
      
      // 显示结果
      const dimensions = this.wasmProcessor.get_dimensions();
      const uint8Array = new Uint8ClampedArray(resultData);
      const imageData = new ImageData(uint8Array, dimensions[0], dimensions[1]);
      
      this.resultCanvas.width = dimensions[0];
      this.resultCanvas.height = dimensions[1];
      this.resultCtx.putImageData(imageData, 0, 0);
      
      this.updateStatus(`🎉 处理完成！用时 ${processingTime}ms`, 'success');
      
      document.getElementById('resultInfo')!.textContent = 
        `${this.getBlendModeText(blendMode)} - ${this.images.length} 张图片合成 (单击高亮，双击清除)`;
      
      this.processBtn.disabled = false;
      this.downloadBtn.disabled = false;
      
    } catch (error) {
      this.updateStatus(`❌ 处理失败: ${error}`, 'error');
      this.processBtn.disabled = false;
    }
  }

  // 鼠标交互方法
  private handleMouseMove(e: MouseEvent) {
    if (!this.isWasmReady) return;
    
    const rect = this.resultCanvas.getBoundingClientRect();
    const scaleX = this.resultCanvas.width / rect.width;
    const scaleY = this.resultCanvas.height / rect.height;
    
    const x = Math.floor((e.clientX - rect.left) * scaleX);
    const y = Math.floor((e.clientY - rect.top) * scaleY);
    
    if (x >= 0 && x < this.resultCanvas.width && y >= 0 && y < this.resultCanvas.height) {
      this.showPixelInfo(e.clientX, e.clientY, x, y);
    }
  }

  private showPixelInfo(mouseX: number, mouseY: number, canvasX: number, canvasY: number) {
    try {
      const rgb = this.wasmProcessor.get_pixel_rgb(canvasX, canvasY);
      const contributingImage = this.wasmProcessor.get_contributing_image(canvasX, canvasY);
      
      this.pixelInfo.innerHTML = `
        <div>坐标: (${canvasX}, ${canvasY})</div>
        <div>RGB: (${rgb[0]}, ${rgb[1]}, ${rgb[2]})</div>
        <div>贡献图片: ${contributingImage + 1}</div>
        <div style="margin-top: 4px; font-size: 10px;">💡 点击高亮贡献图片</div>
      `;
      
      this.pixelInfo.style.left = (mouseX + 10) + 'px';
      this.pixelInfo.style.top = (mouseY - 70) + 'px';
      this.pixelInfo.style.display = 'block';
    } catch (error) {
      console.error('Error getting pixel info:', error);
    }
  }

  private handleMouseLeave() {
    this.pixelInfo.style.display = 'none';
  }

  private handleClick(e: MouseEvent) {
    if (!this.isWasmReady) return;
    
    const rect = this.resultCanvas.getBoundingClientRect();
    const scaleX = this.resultCanvas.width / rect.width;
    const scaleY = this.resultCanvas.height / rect.height;
    
    const x = Math.floor((e.clientX - rect.left) * scaleX);
    const y = Math.floor((e.clientY - rect.top) * scaleY);
    
    if (x >= 0 && x < this.resultCanvas.width && y >= 0 && y < this.resultCanvas.height) {
      this.highlightContributingImage(x, y);
    }
  }

  private highlightContributingImage(x: number, y: number) {
    try {
      const contributingImageIndex = this.wasmProcessor.get_contributing_image(x, y);
      
      // 在预览画布中显示高亮图片
      const img = this.images[contributingImageIndex];
      this.previewCtx.clearRect(0, 0, this.previewCanvas.width, this.previewCanvas.height);
      this.previewCtx.drawImage(img.element, 0, 0, this.previewCanvas.width, this.previewCanvas.height);
      
      // 添加高亮边框
      this.previewCtx.strokeStyle = '#ff6b6b';
      this.previewCtx.lineWidth = 4;
      this.previewCtx.strokeRect(2, 2, this.previewCanvas.width - 4, this.previewCanvas.height - 4);
      
      // 在原图上标记位置
      this.drawHighlightMarker(
        this.previewCtx, 
        x * this.previewCanvas.width / this.resultCanvas.width, 
        y * this.previewCanvas.height / this.resultCanvas.height
      );
      
      // 在结果画布上显示高亮版本
      const highlightedData = this.wasmProcessor.get_highlighted_image(contributingImageIndex, 0.5);
      const dimensions = this.wasmProcessor.get_dimensions();
      const uint8Array = new Uint8ClampedArray(highlightedData);
      const highlightedImageData = new ImageData(uint8Array, dimensions[0], dimensions[1]);
      this.resultCtx.putImageData(highlightedImageData, 0, 0);
      
      // 更新信息
      document.getElementById('previewInfo')!.textContent = 
        `🎯 高亮图片 ${contributingImageIndex + 1} - ${img.file.name}`;
      
    } catch (error) {
      console.error('Error highlighting image:', error);
    }
  }

  private drawHighlightMarker(ctx: CanvasRenderingContext2D, x: number, y: number) {
    ctx.globalAlpha = 0.6;
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(x, y, 12, 0, 2 * Math.PI);
    ctx.fill();
    
    ctx.globalAlpha = 0.9;
    ctx.fillStyle = '#ff4757';
    ctx.beginPath();
    ctx.arc(x, y, 8, 0, 2 * Math.PI);
    ctx.fill();
    
    ctx.globalAlpha = 1;
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(x, y, 8, 0, 2 * Math.PI);
    ctx.stroke();
    
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(x, y, 2, 0, 2 * Math.PI);
    ctx.fill();
    
    ctx.globalAlpha = 1;
  }

  private clearHighlight() {
    if (!this.isWasmReady) return;
    
    try {
      const blendMode = this.blendModeSelect.value;
      let resultData;
      
      switch (blendMode) {
        case 'max':
          resultData = this.wasmProcessor.process_max_stack();
          break;
        case 'min':
          resultData = this.wasmProcessor.process_min_stack();
          break;
        case 'average':
          resultData = this.wasmProcessor.process_average_blend();
          break;
        case 'add':
          resultData = this.wasmProcessor.process_add_blend();
          break;
      }
      
      const dimensions = this.wasmProcessor.get_dimensions();
      const uint8Array = new Uint8ClampedArray(resultData);
      const imageData = new ImageData(uint8Array, dimensions[0], dimensions[1]);
      this.resultCtx.putImageData(imageData, 0, 0);
      
      document.getElementById('previewInfo')!.textContent = 
        `预览完成 - ${this.images.length} 张图片已就绪`;
      
    } catch (error) {
      console.error('Error clearing highlight:', error);
    }
  }

  private downloadResult() {
    this.resultCanvas.toBlob((blob) => {
      if (!blob) return;
      
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `astro-wasm-${this.blendModeSelect.value}-stack-result.png`;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
      
      this.updateStatus('💾 结果已下载', 'success');
    }, 'image/png');
  }

  private clearAll() {
    if (this.wasmProcessor) {
      this.wasmProcessor.clear();
    }
    this.images = [];
    
    this.previewCtx.clearRect(0, 0, this.previewCanvas.width, this.previewCanvas.height);
    this.resultCtx.clearRect(0, 0, this.resultCanvas.width, this.resultCanvas.height);
    
    this.imageFiles.value = '';
    this.updateFileList();
    this.processBtn.disabled = true;
    this.downloadBtn.disabled = true;
    
    document.getElementById('previewInfo')!.textContent = '等待加载图片...';
    document.getElementById('resultInfo')!.textContent = '等待处理...';
    
    this.updateStatus('🔧 已清除所有数据', 'info');
  }

  private getBlendModeText(mode: string): string {
    const modes: Record<string, string> = {
      'max': '最大值堆叠',
      'min': '最小值堆叠', 
      'average': '平均值混合',
      'add': '加法混合'
    };
    return modes[mode] || mode;
  }

  private updateStatus(message: string, type: 'info' | 'success' | 'error' = 'info') {
    this.status.textContent = message;
    this.status.className = `status ${type}`;
  }
}
```

## 📄 主页面

创建或更新 `src/pages/index.astro`:

```astro
---
// src/pages/index.astro
import Layout from '../layouts/Layout.astro';
import ImageProcessor from '../components/ImageProcessor.astro';
import WasmLoader from '../components/WasmLoader.astro';
---

<Layout title="WASM 图片堆叠处理器">
  <main>
    <h1>🦀 Astro + Rust WASM 图片堆叠处理器</h1>
    <p class="subtitle">高性能图片合成，现代 Web 技术的完美结合</p>
    
    <WasmLoader />
    <ImageProcessor />
  </main>
</Layout>

<style>
  main {
    margin: auto;
    padding: 1rem;
    width: 100%;
    max-width: 1400px;
    color: white;
    font-size: 20px;
    line-height: 1.6;
  }
  
  h1 {
    font-size: 2.5rem;
    font-weight: 700;
    line-height: 1;
    text-align: center;
    margin-bottom: 1em;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }
  
  .subtitle {
    text-align: center;
    color: #666;
    margin-bottom: 2em;
    font-size: 1.1rem;
  }
</style>
```

## 🚀 部署和使用

### 1. 开发模式

```bash
# 启动开发服务器
npm run dev

# 访问
open http://localhost:4321
```

### 2. 构建生产版本

```bash
# 构建
npm run build

# 预览
npm run preview
```

### 3. 部署到 Vercel/Netlify

```bash
# Vercel
npm install -g vercel
vercel

# Netlify
npm run build
# 上传 dist/ 目录
```

## 🔧 故障排除

### 常见问题

1. **WASM 文件 404 错误**
   - 确保 WASM 文件在 `public/wasm/` 目录下
   - 检查文件路径是否正确

2. **模块导入失败**
   - 确保使用 HTTP 服务器而非 file:// 协议
   - 检查 Astro 配置中的 Vite 设置

3. **TypeScript 错误**
   - 添加类型声明文件
   - 使用 `// @ts-ignore` 临时忽略类型错误

### 调试技巧

```javascript
// 在浏览器控制台中调试
console.log('WASM 模块状态:', window.WasmLoader?.getInstance());

// 检查文件加载
fetch('/wasm/image_stack_wasm.js')
  .then(r => console.log('WASM JS 文件:', r.status))
  .catch(e => console.error('加载失败:', e));
```

## 📈 性能优化

1. **预加载 WASM 模块**
2. **使用 Web Workers** (高级用法)
3. **启用 Gzip 压缩**
4. **CDN 部署 WASM 文件**

现在你的 WASM 模块已经完美集成到 Astro 项目中了！🎉
