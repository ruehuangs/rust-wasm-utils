mod utils;

use wasm_bindgen::prelude::*;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
    
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen]
pub struct ImageStackProcessor {
    images: Vec<Vec<u8>>,
    width: u32,
    height: u32,
    result_data: Option<Vec<u8>>,
    original_images_data: Vec<Vec<u8>>,
    transparent_background: bool,
    antialiasing_enabled: bool,
    antialiasing_strength: f32,
}

#[wasm_bindgen]
impl ImageStackProcessor {
    #[wasm_bindgen(constructor)]
    pub fn new() -> ImageStackProcessor {
        utils::set_panic_hook();
        
        ImageStackProcessor {
            images: Vec::new(),
            width: 0,
            height: 0,
            result_data: None,
            original_images_data: Vec::new(),
            transparent_background: true,
            antialiasing_enabled: true,
            antialiasing_strength: 0.5,
        }
    }

    /// 添加图片数据到处理器
    #[wasm_bindgen]
    pub fn add_image(&mut self, image_data: &[u8], width: u32, height: u32) -> Result<(), JsValue> {
        if self.images.is_empty() {
            self.width = width;
            self.height = height;
        } else if self.width != width || self.height != height {
            return Err(JsValue::from_str("All images must have the same dimensions"));
        }

        // 确保数据长度正确 (RGBA)
        let expected_len = (width * height * 4) as usize;
        if image_data.len() != expected_len {
            return Err(JsValue::from_str(&format!(
                "Invalid image data length. Expected {}, got {}",
                expected_len,
                image_data.len()
            )));
        }

        self.images.push(image_data.to_vec());
        self.original_images_data.push(image_data.to_vec());
        
        console_log!("Added image {}, size: {}x{}", self.images.len(), width, height);
        Ok(())
    }

    /// 执行最大值堆叠处理
    #[wasm_bindgen]
    pub fn process_max_stack(&mut self) -> Result<Vec<u8>, JsValue> {
        if self.images.is_empty() {
            return Err(JsValue::from_str("No images to process"));
        }

        let pixel_count = (self.width * self.height) as usize;
        let mut result = vec![0u8; pixel_count * 4];

        console_log!("Processing {} images with max stack algorithm", self.images.len());

        // 对每个像素位置执行最大值堆叠
        for pixel_idx in 0..pixel_count {
            let base_idx = pixel_idx * 4;
            
            let mut max_r = 0u8;
            let mut max_g = 0u8;
            let mut max_b = 0u8;

            // 遍历所有图片，找到每个通道的最大值
            for image in &self.images {
                max_r = max_r.max(image[base_idx]);
                max_g = max_g.max(image[base_idx + 1]);
                max_b = max_b.max(image[base_idx + 2]);
            }

            result[base_idx] = max_r;
            result[base_idx + 1] = max_g;
            result[base_idx + 2] = max_b;
            // 根据设置决定 Alpha 通道
            result[base_idx + 3] = if self.transparent_background && max_r == 0 && max_g == 0 && max_b == 0 {
                0
            } else {
                255
            };
        }

        // 应用抗锯齿处理
        if self.antialiasing_enabled {
            self.apply_edge_antialiasing(&mut result);
            console_log!("Applied antialiasing to max stack result");
        }

        self.result_data = Some(result.clone());

        console_log!("Max stack processing completed");
        Ok(result)
    }

    /// 执行平均值混合处理
    #[wasm_bindgen]
    pub fn process_average_blend(&mut self) -> Result<Vec<u8>, JsValue> {
        if self.images.is_empty() {
            return Err(JsValue::from_str("No images to process"));
        }

        let pixel_count = (self.width * self.height) as usize;
        let mut result = vec![0u8; pixel_count * 4];
        let image_count = self.images.len() as u32;

        console_log!("Processing {} images with average blend algorithm", image_count);

        for pixel_idx in 0..pixel_count {
            let base_idx = pixel_idx * 4;
            
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;

            for image in &self.images {
                sum_r += image[base_idx] as u32;
                sum_g += image[base_idx + 1] as u32;
                sum_b += image[base_idx + 2] as u32;
            }

            let avg_r = (sum_r / image_count) as u8;
            let avg_g = (sum_g / image_count) as u8;
            let avg_b = (sum_b / image_count) as u8;

            result[base_idx] = avg_r;
            result[base_idx + 1] = avg_g;
            result[base_idx + 2] = avg_b;
            // 根据设置决定 Alpha 通道
            result[base_idx + 3] = if self.transparent_background && avg_r == 0 && avg_g == 0 && avg_b == 0 {
                0
            } else {
                255
            };
        }

        // 应用抗锯齿处理
        if self.antialiasing_enabled {
            self.apply_edge_antialiasing(&mut result);
            console_log!("Applied antialiasing to average blend result");
        }

        self.result_data = Some(result.clone());

        console_log!("Average blend processing completed");
        Ok(result)
    }

    /// 执行最小值堆叠处理
    #[wasm_bindgen]
    pub fn process_min_stack(&mut self) -> Result<Vec<u8>, JsValue> {
        if self.images.is_empty() {
            return Err(JsValue::from_str("No images to process"));
        }

        let pixel_count = (self.width * self.height) as usize;
        let mut result = vec![255u8; pixel_count * 4]; // 初始化为最大值

        console_log!("Processing {} images with min stack algorithm", self.images.len());

        for pixel_idx in 0..pixel_count {
            let base_idx = pixel_idx * 4;
            
            let mut min_r = 255u8;
            let mut min_g = 255u8;
            let mut min_b = 255u8;

            for image in &self.images {
                min_r = min_r.min(image[base_idx]);
                min_g = min_g.min(image[base_idx + 1]);
                min_b = min_b.min(image[base_idx + 2]);
            }

            result[base_idx] = min_r;
            result[base_idx + 1] = min_g;
            result[base_idx + 2] = min_b;
            // 根据设置决定 Alpha 通道
            result[base_idx + 3] = if self.transparent_background && min_r == 0 && min_g == 0 && min_b == 0 {
                0
            } else {
                255
            };
        }

        // 应用抗锯齿处理
        if self.antialiasing_enabled {
            self.apply_edge_antialiasing(&mut result);
            console_log!("Applied antialiasing to min stack result");
        }

        self.result_data = Some(result.clone());

        console_log!("Min stack processing completed");
        Ok(result)
    }

    /// 执行加法混合处理
    #[wasm_bindgen]
    pub fn process_add_blend(&mut self) -> Result<Vec<u8>, JsValue> {
        if self.images.is_empty() {
            return Err(JsValue::from_str("No images to process"));
        }

        let pixel_count = (self.width * self.height) as usize;
        let mut result = vec![0u8; pixel_count * 4];

        console_log!("Processing {} images with add blend algorithm", self.images.len());

        for pixel_idx in 0..pixel_count {
            let base_idx = pixel_idx * 4;
            
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;

            for image in &self.images {
                sum_r += image[base_idx] as u32;
                sum_g += image[base_idx + 1] as u32;
                sum_b += image[base_idx + 2] as u32;
            }

            let add_r = sum_r.min(255) as u8;
            let add_g = sum_g.min(255) as u8;
            let add_b = sum_b.min(255) as u8;

            result[base_idx] = add_r;
            result[base_idx + 1] = add_g;
            result[base_idx + 2] = add_b;
            // 根据设置决定 Alpha 通道
            result[base_idx + 3] = if self.transparent_background && add_r == 0 && add_g == 0 && add_b == 0 {
                0
            } else {
                255
            };
        }

        // 应用抗锯齿处理
        if self.antialiasing_enabled {
            self.apply_edge_antialiasing(&mut result);
            console_log!("Applied antialiasing to add blend result");
        }

        self.result_data = Some(result.clone());

        console_log!("Add blend processing completed");
        Ok(result)
    }

    /// 获取指定位置像素的贡献图片编号
    #[wasm_bindgen]
    pub fn get_contributing_image(&self, x: u32, y: u32) -> Result<u32, JsValue> {
        if x >= self.width || y >= self.height {
            return Err(JsValue::from_str("Coordinates out of bounds"));
        }

        let result_data = match &self.result_data {
            Some(data) => data,
            None => return Err(JsValue::from_str("No processed result available")),
        };

        let pixel_idx = ((y * self.width + x) * 4) as usize;
        let result_r = result_data[pixel_idx];
        let result_g = result_data[pixel_idx + 1];
        let result_b = result_data[pixel_idx + 2];

        // 找到对该像素贡献最大值的图片
        for (image_idx, image) in self.original_images_data.iter().enumerate() {
            let img_r = image[pixel_idx];
            let img_g = image[pixel_idx + 1];
            let img_b = image[pixel_idx + 2];

            // 检查是否为最大值贡献者
            if img_r == result_r || img_g == result_g || img_b == result_b {
                console_log!("Contributing image for pixel ({}, {}): {}", x, y, image_idx);
                return Ok(image_idx as u32);
            }
        }

        // 如果没有找到贡献者，返回第一张图片
        Ok(0)
    }

    /// 获取指定位置的像素RGB值
    #[wasm_bindgen]
    pub fn get_pixel_rgb(&self, x: u32, y: u32) -> Result<Vec<u8>, JsValue> {
        if x >= self.width || y >= self.height {
            return Err(JsValue::from_str("Coordinates out of bounds"));
        }

        let result_data = match &self.result_data {
            Some(data) => data,
            None => return Err(JsValue::from_str("No processed result available")),
        };

        let pixel_idx = ((y * self.width + x) * 4) as usize;
        Ok(vec![
            result_data[pixel_idx],     // R
            result_data[pixel_idx + 1], // G
            result_data[pixel_idx + 2], // B
        ])
    }

    /// 获取指定图片的高亮版本（提高亮度）
    #[wasm_bindgen]
    pub fn get_highlighted_image(&self, image_index: u32, opacity: f32) -> Result<Vec<u8>, JsValue> {
        if image_index as usize >= self.original_images_data.len() {
            return Err(JsValue::from_str("Image index out of bounds"));
        }

        let result_data = match &self.result_data {
            Some(data) => data,
            None => return Err(JsValue::from_str("No processed result available")),
        };

        let original_image = &self.original_images_data[image_index as usize];
        let pixel_count = (self.width * self.height) as usize;
        let mut highlighted = result_data.clone();

        // 使用 screen 混合模式提高亮度
        for pixel_idx in 0..pixel_count {
            let base_idx = pixel_idx * 4;
            
            let orig_r = original_image[base_idx] as f32;
            let orig_g = original_image[base_idx + 1] as f32;
            let orig_b = original_image[base_idx + 2] as f32;
            
            let result_r = highlighted[base_idx] as f32;
            let result_g = highlighted[base_idx + 1] as f32;
            let result_b = highlighted[base_idx + 2] as f32;

            // Screen blend formula: 1 - (1 - a) * (1 - b)
            let screen_r = 255.0 - (255.0 - result_r) * (255.0 - orig_r * opacity) / 255.0;
            let screen_g = 255.0 - (255.0 - result_g) * (255.0 - orig_g * opacity) / 255.0;
            let screen_b = 255.0 - (255.0 - result_b) * (255.0 - orig_b * opacity) / 255.0;

            highlighted[base_idx] = screen_r.min(255.0) as u8;
            highlighted[base_idx + 1] = screen_g.min(255.0) as u8;
            highlighted[base_idx + 2] = screen_b.min(255.0) as u8;
        }

        console_log!("Generated highlighted image for index {}", image_index);
        Ok(highlighted)
    }

    /// 获取图片数量
    #[wasm_bindgen]
    pub fn get_image_count(&self) -> u32 {
        self.images.len() as u32
    }

    /// 获取图片尺寸
    #[wasm_bindgen]
    pub fn get_dimensions(&self) -> Vec<u32> {
        vec![self.width, self.height]
    }

    /// 设置透明背景
    #[wasm_bindgen]
    pub fn set_transparent_background(&mut self, transparent: bool) {
        self.transparent_background = transparent;
        console_log!("Set transparent background: {}", transparent);
    }

    /// 获取透明背景设置
    #[wasm_bindgen]
    pub fn get_transparent_background(&self) -> bool {
        self.transparent_background
    }

    /// 设置抗锯齿
    #[wasm_bindgen]
    pub fn set_antialiasing(&mut self, enabled: bool, strength: f32) {
        self.antialiasing_enabled = enabled;
        self.antialiasing_strength = strength.max(0.0).min(1.0);
        console_log!("Set antialiasing: enabled={}, strength={}", enabled, self.antialiasing_strength);
    }

    /// 获取抗锯齿设置
    #[wasm_bindgen]
    pub fn get_antialiasing_enabled(&self) -> bool {
        self.antialiasing_enabled
    }

    /// 获取抗锯齿强度
    #[wasm_bindgen]
    pub fn get_antialiasing_strength(&self) -> f32 {
        self.antialiasing_strength
    }

    /// 应用抗锯齿处理
    fn apply_antialiasing(&self, data: &mut Vec<u8>) {
        if !self.antialiasing_enabled || self.antialiasing_strength == 0.0 {
            return;
        }

        let width = self.width as usize;
        let height = self.height as usize;
        let mut smoothed = data.clone();

        // 使用高斯模糊进行抗锯齿
        let kernel_size = 3;
        let kernel_radius = kernel_size / 2;

        // 高斯核权重 (3x3)
        let kernel = [
            0.0625, 0.125, 0.0625,
            0.125,  0.25,  0.125,
            0.0625, 0.125, 0.0625,
        ];

        for y in kernel_radius..height - kernel_radius {
            for x in kernel_radius..width - kernel_radius {
                let pixel_idx = (y * width + x) * 4;

                let mut sum_r = 0.0;
                let mut sum_g = 0.0;
                let mut sum_b = 0.0;
                let mut sum_a = 0.0;

                // 应用高斯核
                for ky in 0..kernel_size {
                    for kx in 0..kernel_size {
                        let sample_y = y + ky - kernel_radius;
                        let sample_x = x + kx - kernel_radius;
                        let sample_idx = (sample_y * width + sample_x) * 4;
                        let weight = kernel[ky * kernel_size + kx];

                        sum_r += data[sample_idx] as f32 * weight;
                        sum_g += data[sample_idx + 1] as f32 * weight;
                        sum_b += data[sample_idx + 2] as f32 * weight;
                        sum_a += data[sample_idx + 3] as f32 * weight;
                    }
                }

                // 混合原始像素和平滑像素
                let strength = self.antialiasing_strength;
                let inv_strength = 1.0 - strength;

                smoothed[pixel_idx] = (data[pixel_idx] as f32 * inv_strength + sum_r * strength) as u8;
                smoothed[pixel_idx + 1] = (data[pixel_idx + 1] as f32 * inv_strength + sum_g * strength) as u8;
                smoothed[pixel_idx + 2] = (data[pixel_idx + 2] as f32 * inv_strength + sum_b * strength) as u8;
                smoothed[pixel_idx + 3] = (data[pixel_idx + 3] as f32 * inv_strength + sum_a * strength) as u8;
            }
        }

        *data = smoothed;
    }

    /// 边缘检测抗锯齿 (更高级的方法)
    fn apply_edge_antialiasing(&self, data: &mut Vec<u8>) {
        if !self.antialiasing_enabled {
            return;
        }

        let width = self.width as usize;
        let height = self.height as usize;
        let mut result = data.clone();

        // Sobel 边缘检测核
        let sobel_x = [-1, 0, 1, -2, 0, 2, -1, 0, 1];
        let sobel_y = [-1, -2, -1, 0, 0, 0, 1, 2, 1];

        for y in 1..height - 1 {
            for x in 1..width - 1 {
                let pixel_idx = (y * width + x) * 4;

                // 计算边缘强度
                let mut edge_x = 0.0;
                let mut edge_y = 0.0;

                for ky in 0..3 {
                    for kx in 0..3 {
                        let sample_y = y + ky - 1;
                        let sample_x = x + kx - 1;
                        let sample_idx = (sample_y * width + sample_x) * 4;

                        // 使用亮度计算边缘
                        let luminance = (data[sample_idx] as f32 * 0.299 +
                                       data[sample_idx + 1] as f32 * 0.587 +
                                       data[sample_idx + 2] as f32 * 0.114) / 255.0;

                        let kernel_idx = ky * 3 + kx;
                        edge_x += luminance * sobel_x[kernel_idx] as f32;
                        edge_y += luminance * sobel_y[kernel_idx] as f32;
                    }
                }

                let edge_magnitude = (edge_x * edge_x + edge_y * edge_y).sqrt();

                // 如果检测到边缘，应用平滑
                if edge_magnitude > 0.1 {
                    let mut sum_r = 0.0;
                    let mut sum_g = 0.0;
                    let mut sum_b = 0.0;
                    let mut count = 0.0;

                    // 3x3 平均滤波
                    for ky in 0..3 {
                        for kx in 0..3 {
                            let sample_y = y + ky - 1;
                            let sample_x = x + kx - 1;
                            let sample_idx = (sample_y * width + sample_x) * 4;

                            sum_r += data[sample_idx] as f32;
                            sum_g += data[sample_idx + 1] as f32;
                            sum_b += data[sample_idx + 2] as f32;
                            count += 1.0;
                        }
                    }

                    let avg_r = sum_r / count;
                    let avg_g = sum_g / count;
                    let avg_b = sum_b / count;

                    // 根据边缘强度和设置强度混合
                    let blend_factor = (edge_magnitude * self.antialiasing_strength).min(1.0);
                    let inv_blend = 1.0 - blend_factor;

                    result[pixel_idx] = (data[pixel_idx] as f32 * inv_blend + avg_r * blend_factor) as u8;
                    result[pixel_idx + 1] = (data[pixel_idx + 1] as f32 * inv_blend + avg_g * blend_factor) as u8;
                    result[pixel_idx + 2] = (data[pixel_idx + 2] as f32 * inv_blend + avg_b * blend_factor) as u8;
                }
            }
        }

        *data = result;
    }

    /// 清除所有数据
    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.images.clear();
        self.original_images_data.clear();
        self.result_data = None;
        self.width = 0;
        self.height = 0;
        console_log!("Cleared all image data");
    }
}
