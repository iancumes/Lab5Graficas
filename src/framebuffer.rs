// Módulo para el framebuffer y z-buffer

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<u32>,
    pub zbuffer: Vec<f32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Framebuffer {
            width,
            height,
            buffer: vec![0; width * height],
            zbuffer: vec![f32::INFINITY; width * height],
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.buffer.fill(color);
        self.zbuffer.fill(f32::INFINITY);
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32, depth: f32) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            if depth < self.zbuffer[index] {
                self.buffer[index] = color;
                self.zbuffer[index] = depth;
            }
        }
    }

    // Para anillos con transparencia
    pub fn set_pixel_with_alpha(&mut self, x: usize, y: usize, color: u32, alpha: f32, depth: f32) {
        if x < self.width && y < self.height && alpha > 0.01 {
            let index = y * self.width + x;
            if depth < self.zbuffer[index] + 0.1 {  // Permite que anillos se vean sobre el planeta
                if alpha >= 0.99 {
                    // Totalmente opaco
                    self.buffer[index] = color;
                    self.zbuffer[index] = depth;
                } else {
                    // Alpha blending
                    let existing = self.buffer[index];
                    let r_new = ((color >> 16) & 0xFF) as f32;
                    let g_new = ((color >> 8) & 0xFF) as f32;
                    let b_new = (color & 0xFF) as f32;
                    
                    let r_old = ((existing >> 16) & 0xFF) as f32;
                    let g_old = ((existing >> 8) & 0xFF) as f32;
                    let b_old = (existing & 0xFF) as f32;
                    
                    let r = (r_new * alpha + r_old * (1.0 - alpha)) as u32;
                    let g = (g_new * alpha + g_old * (1.0 - alpha)) as u32;
                    let b = (b_new * alpha + b_old * (1.0 - alpha)) as u32;
                    
                    self.buffer[index] = (r << 16) | (g << 8) | b;
                }
            }
        }
    }
}
