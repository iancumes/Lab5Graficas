// Módulo para funciones de ruido procedural

pub fn noise2d(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - x.floor();
    let yf = y - y.floor();

    let hash = |x: i32, y: i32| -> f32 {
        let n = x.wrapping_mul(374761393) + y.wrapping_mul(668265263);
        let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        ((n ^ (n >> 16)) & 0x7fffffff) as f32 / 2147483647.0
    };

    let a = hash(xi, yi);
    let b = hash(xi + 1, yi);
    let c = hash(xi, yi + 1);
    let d = hash(xi + 1, yi + 1);

    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);

    let x1 = a * (1.0 - u) + b * u;
    let x2 = c * (1.0 - u) + d * u;
    x1 * (1.0 - v) + x2 * v
}

pub fn noise3d(x: f32, y: f32, z: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - x.floor();
    let yf = y - y.floor();
    let zf = z - z.floor();

    let hash = |x: i32, y: i32, z: i32| -> f32 {
        let n = x.wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263))
            .wrapping_add(z.wrapping_mul(1274126177));
        let n = (n ^ (n >> 13)).wrapping_mul(1911520717);
        ((n ^ (n >> 16)) & 0x7fffffff) as f32 / 2147483647.0
    };

    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let w = zf * zf * (3.0 - 2.0 * zf);

    let a = hash(xi, yi, zi);
    let b = hash(xi + 1, yi, zi);
    let c = hash(xi, yi + 1, zi);
    let d = hash(xi + 1, yi + 1, zi);
    let e = hash(xi, yi, zi + 1);
    let f = hash(xi + 1, yi, zi + 1);
    let g = hash(xi, yi + 1, zi + 1);
    let h = hash(xi + 1, yi + 1, zi + 1);

    let x1 = a * (1.0 - u) + b * u;
    let x2 = c * (1.0 - u) + d * u;
    let y1 = x1 * (1.0 - v) + x2 * v;

    let x3 = e * (1.0 - u) + f * u;
    let x4 = g * (1.0 - u) + h * u;
    let y2 = x3 * (1.0 - v) + x4 * v;

    y1 * (1.0 - w) + y2 * w
}

pub fn fbm(x: f32, y: f32, z: f32, octaves: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    let mut max_value = 0.0;

    for _ in 0..octaves {
        value += noise3d(x * frequency, y * frequency, z * frequency) * amplitude;
        max_value += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    value / max_value
}

pub fn turbulence(x: f32, y: f32, z: f32, octaves: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;

    for _ in 0..octaves {
        value += noise3d(x * frequency, y * frequency, z * frequency).abs() * amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    value
}
