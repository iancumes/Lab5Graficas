// Módulo para manejo de colores

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }

    pub fn from_float(r: f32, g: f32, b: f32) -> Self {
        Color {
            r: (r.clamp(0.0, 1.0) * 255.0) as u8,
            g: (g.clamp(0.0, 1.0) * 255.0) as u8,
            b: (b.clamp(0.0, 1.0) * 255.0) as u8,
        }
    }

    pub fn to_u32(&self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub fn lerp(a: Color, b: Color, t: f32) -> Color {
        Color::from_float(
            a.r as f32 / 255.0 * (1.0 - t) + b.r as f32 / 255.0 * t,
            a.g as f32 / 255.0 * (1.0 - t) + b.g as f32 / 255.0 * t,
            a.b as f32 / 255.0 * (1.0 - t) + b.b as f32 / 255.0 * t,
        )
    }
}
