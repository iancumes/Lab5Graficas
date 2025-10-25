// Módulo de shaders - Cada planeta tiene su shader único y distintivo
use crate::color::Color;
use crate::vertex::Fragment;
use crate::noise::{fbm, noise3d, turbulence};
use nalgebra_glm::vec3;

// ===== SHADER 1: SOL (ESTRELLA) =====
// Efectos dramáticos: Pulsos, corona brillante, manchas solares grandes
pub fn sun_shader(fragment: &Fragment, time: f32) -> Color {
    let pos = &fragment.world_position;
    
    // Capa 1: Base amarilla-naranja con variación
    let base_noise = fbm(pos.x * 1.5, pos.y * 1.5, pos.z * 1.5, 4);
    let base_r = 1.0;
    let base_g = 0.85 + base_noise * 0.15;
    let base_b = 0.2 + base_noise * 0.1;

    // Capa 2: MANCHAS SOLARES GRANDES Y OSCURAS
    let spot_scale = 3.0;
    let spot_noise = fbm(
        pos.x * spot_scale + time * 0.1, 
        pos.y * spot_scale, 
        pos.z * spot_scale + time * 0.1, 
        5
    );
    // Manchas más grandes y más oscuras
    let spot_intensity = if spot_noise > 0.65 {
        0.4 - (spot_noise - 0.65) * 1.5  // Muy oscuro
    } else {
        1.0
    };

    // Capa 3: TURBULENCIA VISIBLE - Células de convección
    let cell_pattern = (pos.x * 8.0 + time).sin() * (pos.y * 8.0).cos() * (pos.z * 8.0 - time).sin();
    let cells = (cell_pattern * 0.5 + 0.5) * 0.3;

    // Capa 4: CORONA SOLAR MUY BRILLANTE
    let edge = 1.0 - fragment.normal.z.abs();
    let corona = edge.powf(3.0) * 1.5;  // Corona mucho más intensa

    // Capa 5: PULSOS DE ENERGÍA
    let pulse = ((time * 2.0).sin() * 0.5 + 0.5) * 0.2;

    // Capa 6: LLAMARADAS SOLARES (protuberancias)
    let flare_noise = turbulence(pos.x * 20.0 + time * 5.0, pos.y * 20.0, pos.z * 20.0, 3);
    let flares = if flare_noise > 1.2 && edge > 0.3 { 
        (flare_noise - 1.2) * 2.0 
    } else { 
        0.0 
    };

    let final_r = ((base_r * spot_intensity + cells + corona + pulse + flares) * 1.2).min(1.5);
    let final_g = ((base_g * spot_intensity + cells * 0.8 + corona * 0.9 + pulse * 0.8 + flares * 0.8) * 1.1).min(1.2);
    let final_b = ((base_b * spot_intensity + cells * 0.3 + corona * 0.5 + pulse * 0.5 + flares * 0.4) * 1.0).min(0.8);

    Color::from_float(final_r, final_g, final_b)
}

// ===== SHADER 2: PLANETA ROCOSO (TIERRA) =====
// Montañas visibles, océanos brillantes, nubes obvias
pub fn rocky_planet_shader(fragment: &Fragment, time: f32) -> Color {
    let pos = &fragment.world_position;
    let normal = &fragment.normal;
    
    // Capa 1: CONTINENTES VS OCÉANOS - Muy definido
    let landmass = fbm(pos.x * 2.5, pos.y * 2.5, pos.z * 2.5, 6);
    let is_land = landmass > 0.48;
    let is_water = !is_land;
    
    // Capa 2: TOPOGRAFÍA - Montañas muy visibles con bump mapping
    let mountain_noise = fbm(pos.x * 12.0, pos.y * 12.0, pos.z * 12.0, 5);
    let is_mountain = is_land && mountain_noise > 0.65;
    let is_plains = is_land && mountain_noise <= 0.65 && mountain_noise > 0.4;
    let is_lowland = is_land && mountain_noise <= 0.4;
    
    // Colores base muy diferenciados
    let color = if is_mountain {
        // Montañas: Gris/marrón/blanco (nieve en picos)
        let height_factor = (mountain_noise - 0.65) / 0.35;
        if height_factor > 0.6 {
            (0.9, 0.9, 0.95)  // Picos nevados brillantes
        } else {
            (0.45 + height_factor * 0.2, 0.35 + height_factor * 0.15, 0.25)  // Montaña rocosa
        }
    } else if is_plains {
        // Llanuras: Verde/amarillo
        (0.3 + mountain_noise * 0.3, 0.55 + mountain_noise * 0.2, 0.15)
    } else if is_lowland {
        // Tierras bajas: Verde oscuro
        (0.2, 0.45, 0.1)
    } else {
        // OCÉANOS: Azul profundo con variación
        let ocean_depth = fbm(pos.x * 5.0, pos.y * 5.0, pos.z * 5.0, 3);
        (0.05, 0.15 + ocean_depth * 0.2, 0.45 + ocean_depth * 0.25)
    };

    // Capa 3: NUBES DINÁMICAS - Muy visibles
    let cloud_scale = 4.0;
    let clouds = fbm(
        pos.x * cloud_scale + time * 0.3, 
        pos.y * cloud_scale + time * 0.1, 
        pos.z * cloud_scale + time * 0.3, 
        4
    );
    let cloud_cover = if clouds > 0.58 { 
        ((clouds - 0.58) / 0.42).powf(0.7)
    } else { 
        0.0 
    };

    // Capa 4: CASQUETES POLARES - Grandes y visibles
    let latitude = pos.y.abs();
    let ice_threshold = 0.65;
    let polar_ice = if latitude > ice_threshold {
        ((latitude - ice_threshold) / (1.0 - ice_threshold)).powf(1.5)
    } else {
        0.0
    };

    // Capa 5: ATMÓSFERA Y SPECULAR en océanos
    let view_dir = vec3(0.0, 0.0, 1.0);
    let edge = 1.0 - normal.dot(&view_dir).abs();
    let atmosphere = edge.powf(3.0) * 0.4;
    
    // Specular en océanos
    let specular = if is_water {
        let light_dir = vec3(0.5, 0.5, 1.0).normalize();
        let reflect_dir = normal * 2.0 * normal.dot(&light_dir) - light_dir;
        reflect_dir.dot(&view_dir).max(0.0).powf(32.0) * 0.6
    } else {
        0.0
    };

    // Capa 6: Iluminación básica
    let light = normal.z.max(0.3);

    // Combinar todo
    let r = ((color.0 * light * (1.0 - cloud_cover) + cloud_cover * 0.95 + polar_ice * 0.95 + atmosphere * 0.2 + specular) * 1.1).min(1.0);
    let g = ((color.1 * light * (1.0 - cloud_cover) + cloud_cover * 0.95 + polar_ice * 0.95 + atmosphere * 0.4 + specular * 0.9) * 1.1).min(1.0);
    let b = ((color.2 * light * (1.0 - cloud_cover) + cloud_cover * 1.0 + polar_ice + atmosphere * 0.7 + specular * 0.8) * 1.1).min(1.0);

    Color::from_float(r, g, b)
}

// ===== SHADER 3: GIGANTE GASEOSO (JÚPITER) =====
// Bandas muy contrastadas, tormenta grande y roja
pub fn gas_giant_shader(fragment: &Fragment, time: f32) -> Color {
    let pos = &fragment.world_position;
    
    // Capa 1: BANDAS HORIZONTALES MUY MARCADAS
    let latitude = pos.y;
    let band_count = 8.0;
    let band_pattern = ((latitude * band_count + time * 0.2).sin() + 1.0) / 2.0;
    
    // Colores muy diferentes entre bandas
    let band_color = if band_pattern > 0.5 {
        // Banda clara - naranja/beige
        (0.85 + band_pattern * 0.15, 0.65 + band_pattern * 0.2, 0.45)
    } else {
        // Banda oscura - marrón/rojo
        (0.55 - band_pattern * 0.2, 0.35 - band_pattern * 0.1, 0.25)
    };

    // Capa 2: TURBULENCIA EN LOS BORDES DE LAS BANDAS
    let turbulence_amount = turbulence(
        pos.x * 6.0 + time * 0.5, 
        pos.y * 12.0, 
        pos.z * 6.0 - time * 0.5, 
        4
    );
    let turb_offset = (turbulence_amount - 0.5) * 0.4;

    // Capa 3: GRAN MANCHA ROJA - Mucho más grande y visible
    let spot_center_x = -0.2 + (time * 0.05).sin() * 0.1;
    let spot_center_y = 0.15;
    let spot_x = pos.x - spot_center_x;
    let spot_y = pos.y - spot_center_y;
    let spot_dist = (spot_x * spot_x * 4.0 + spot_y * spot_y * 16.0).sqrt();
    
    let red_spot = if spot_dist < 0.5 {
        let intensity = 1.0 - spot_dist / 0.5;
        // Tormenta con rotación interna
        let rotation = noise3d(pos.x * 10.0, pos.y * 10.0, time * 2.0);
        intensity * (0.8 + rotation * 0.2)
    } else {
        0.0
    };

    // Capa 4: VÓRTICES PEQUEÑOS - Múltiples tormentas
    let vortex = turbulence(pos.x * 15.0 + time * 3.0, pos.y * 8.0, pos.z * 15.0 - time * 3.0, 3);
    let small_storms = if vortex > 1.0 { (vortex - 1.0) * 0.3 } else { 0.0 };

    // Capa 5: ILUMINACIÓN
    let light = fragment.normal.z.max(0.4);

    // Capa 6: Variaciones dentro de las bandas
    let details = noise3d(pos.x * 20.0, pos.y * 5.0, pos.z * 20.0) * 0.15;

    let r = ((band_color.0 + turb_offset + red_spot * 0.8 + small_storms * 0.2 + details) * light * 1.2).min(1.0);
    let g = ((band_color.1 + turb_offset + red_spot * 0.2 + small_storms * 0.15 + details) * light * 1.1).min(1.0);
    let b = ((band_color.2 + turb_offset * 0.5 + red_spot * 0.1 + small_storms * 0.1 + details * 0.8) * light).min(1.0);

    Color::from_float(r, g, b)
}

// ===== SHADER 4: VENUS =====
// Atmósfera densa y tóxica, amarillo-verde, muy nuboso
pub fn venus_shader(fragment: &Fragment, time: f32) -> Color {
    let pos = &fragment.world_position;
    
    // Capa 1: BASE AMARILLA-VERDE ÁCIDA
    let base = (0.95, 0.85, 0.45);

    // Capa 2: NUBES DENSAS EN CAPAS MÚLTIPLES
    let clouds_layer1 = fbm(pos.x * 3.0 + time * 0.4, pos.y * 3.0, pos.z * 3.0 + time * 0.4, 5);
    let clouds_layer2 = fbm(pos.x * 5.0 - time * 0.6, pos.y * 5.0 + time * 0.2, pos.z * 5.0, 4);
    let clouds_combined = (clouds_layer1 * 0.6 + clouds_layer2 * 0.4 - 0.5) * 0.6;

    // Capa 3: VIENTOS SUPER-RÁPIDOS - Bandas horizontales de viento
    let wind_pattern = fbm(pos.x * 12.0 + time * 2.0, pos.y * 2.0, pos.z * 12.0, 3);
    let wind_streaks = (wind_pattern - 0.5) * 0.3;

    // Capa 4: TORMENTAS DE ÁCIDO (zonas oscuras)
    let acid_storms = turbulence(pos.x * 8.0, pos.y * 8.0 + time, pos.z * 8.0, 4);
    let dark_zones = if acid_storms > 1.2 { -0.2 } else { 0.0 };

    // Capa 5: ATMÓSFERA BRILLANTE Y ESPESA
    let edge = 1.0 - fragment.normal.z.abs();
    let glow = edge.powf(2.0) * 0.6;

    // Capa 6: Variaciones de color sutiles
    let color_variation = noise3d(pos.x * 10.0, pos.y * 10.0, pos.z * 10.0) * 0.1;

    let r = (base.0 + clouds_combined + wind_streaks + dark_zones + glow + color_variation).min(1.0).max(0.0);
    let g = (base.1 + clouds_combined * 0.9 + wind_streaks * 0.8 + dark_zones + glow * 0.9 + color_variation * 0.8).min(1.0).max(0.0);
    let b = (base.2 + clouds_combined * 0.5 + wind_streaks * 0.4 + dark_zones * 0.5 + glow * 0.7 + color_variation * 0.3).min(1.0).max(0.0);

    Color::from_float(r, g, b)
}

// ===== SHADER 5: NEPTUNO =====
// Azul intenso con manchas oscuras grandes, vientos helados
pub fn neptune_shader(fragment: &Fragment, time: f32) -> Color {
    let pos = &fragment.world_position;
    
    // Capa 1: BASE AZUL MUY INTENSO
    let base = (0.15, 0.35, 0.95);

    // Capa 2: BANDAS ATMOSFÉRICAS SUTILES PERO VISIBLES
    let bands = ((pos.y * 6.0 + time * 0.3).sin() * 0.5 + 0.5) * 0.25;

    // Capa 3: GRAN MANCHA OSCURA (como la de Neptuno)
    let dark_spot_x = pos.x - 0.3;
    let dark_spot_y = pos.y + 0.2;
    let dark_spot_dist = (dark_spot_x * dark_spot_x * 6.0 + dark_spot_y * dark_spot_y * 12.0).sqrt();
    
    let dark_spot = if dark_spot_dist < 0.4 {
        let intensity = 1.0 - dark_spot_dist / 0.4;
        -intensity * 0.4  // Oscurece significativamente
    } else {
        0.0
    };

    // Capa 4: TORMENTAS HELADAS - Patrones de cristales de hielo
    let ice_crystals = turbulence(pos.x * 25.0, pos.y * 25.0, pos.z * 25.0 + time, 4);
    let ice_shine = if ice_crystals > 1.5 { 
        (ice_crystals - 1.5) * 0.8 
    } else { 
        ice_crystals * 0.15 
    };

    // Capa 5: VIENTOS SUPERSÓNICOS - Rayas diagonales
    let wind_angle = pos.x * 8.0 + pos.y * 12.0 + time * 1.5;
    let wind_streaks = (wind_angle.sin() * 0.5 + 0.5) * 0.15;

    // Capa 6: ATMÓSFERA HELADA - Brillo en los bordes
    let edge = 1.0 - fragment.normal.z.abs();
    let frozen_glow = edge.powf(3.0) * 0.5;

    // Iluminación
    let light = fragment.normal.z.max(0.5);

    let r = ((base.0 + bands * 0.3 + dark_spot + ice_shine * 0.4 + wind_streaks * 0.2 + frozen_glow * 0.3) * light).min(1.0).max(0.0);
    let g = ((base.1 + bands * 0.5 + dark_spot + ice_shine * 0.6 + wind_streaks * 0.3 + frozen_glow * 0.5) * light).min(1.0).max(0.0);
    let b = ((base.2 + bands * 0.2 + dark_spot * 0.5 + ice_shine + wind_streaks * 0.4 + frozen_glow * 0.8) * light * 1.1).min(1.0).max(0.0);

    Color::from_float(r, g, b)
}

// ===== SHADER 6: ANILLOS PLANETARIOS =====
// Anillos para gigantes gaseosos con bandas y transparencia
pub fn ring_shader(fragment: &Fragment, time: f32) -> (Color, f32) {
    let pos = &fragment.world_position;
    
    // Calcular distancia desde el centro (radio)
    let radius = (pos.x * pos.x + pos.z * pos.z).sqrt();
    
    // Normalizar radio entre 0 y 1 (asumiendo anillos entre 1.5 y 2.5)
    let normalized_radius = ((radius - 1.5) / 1.0).clamp(0.0, 1.0);
    
    // Capa 1: Bandas principales en los anillos
    let band_count = 15.0;
    let band_pattern = ((normalized_radius * band_count).sin() * 0.5 + 0.5);
    
    // Capa 2: Variación de densidad (transparencia)
    let density = fbm(pos.x * 10.0, pos.y * 2.0, pos.z * 10.0, 4);
    let alpha_base = if band_pattern > 0.4 { 0.7 } else { 0.3 };
    let alpha = (alpha_base * density).clamp(0.0, 0.85);
    
    // Capa 3: Gaps (huecos en los anillos como Cassini Division)
    let gap1 = if normalized_radius > 0.35 && normalized_radius < 0.42 { 
        0.0  // Hueco principal
    } else if normalized_radius > 0.68 && normalized_radius < 0.73 {
        0.1  // Hueco secundario
    } else {
        1.0
    };
    
    // Capa 4: Partículas individuales (ruido de alta frecuencia)
    let particles = turbulence(pos.x * 30.0, pos.y * 5.0, pos.z * 30.0 + time * 0.5, 3);
    let particle_brightness = particles * 0.3;
    
    // Capa 5: Variación de color (más rojizo hacia dentro, más blanco hacia fuera)
    let color_factor = normalized_radius;
    let base_color = if color_factor < 0.5 {
        // Interior: Tonos más rojizos/naranjas
        (0.7 + particle_brightness, 0.5 + particle_brightness, 0.3 + particle_brightness)
    } else {
        // Exterior: Tonos más blancos/grises
        (0.8 + particle_brightness, 0.75 + particle_brightness, 0.65 + particle_brightness)
    };
    
    // Capa 6: Iluminación
    let light = fragment.normal.z.abs().max(0.4);
    
    let final_alpha = alpha * gap1;
    
    let r = (base_color.0 * light * (0.7 + band_pattern * 0.3)).min(1.0);
    let g = (base_color.1 * light * (0.7 + band_pattern * 0.3)).min(1.0);
    let b = (base_color.2 * light * (0.7 + band_pattern * 0.3)).min(1.0);
    
    (Color::from_float(r, g, b), final_alpha)
}

// ===== SHADER 7: LUNA =====
// Luna rocosa con cráteres
pub fn moon_shader(fragment: &Fragment, _time: f32) -> Color {
    let pos = &fragment.world_position;
    
    // Capa 1: Base gris lunar
    let base_gray = 0.6;
    
    // Capa 2: CRÁTERES - múltiples escalas
    let crater_large = noise3d(pos.x * 8.0, pos.y * 8.0, pos.z * 8.0);
    let crater_medium = noise3d(pos.x * 20.0, pos.y * 20.0, pos.z * 20.0);
    let crater_small = noise3d(pos.x * 50.0, pos.y * 50.0, pos.z * 50.0);
    
    // Crear cráteres como depresiones oscuras
    let crater_effect = if crater_large > 0.7 {
        -0.3  // Cráter grande
    } else if crater_medium > 0.75 {
        -0.15  // Cráter mediano
    } else if crater_small > 0.8 {
        -0.08  // Cráter pequeño
    } else {
        0.0
    };
    
    // Capa 3: Mares lunares (áreas oscuras)
    let maria = fbm(pos.x * 3.0, pos.y * 3.0, pos.z * 3.0, 4);
    let maria_dark = if maria > 0.6 { -0.2 } else { 0.0 };
    
    // Capa 4: Textura rocosa general
    let rocky_texture = turbulence(pos.x * 15.0, pos.y * 15.0, pos.z * 15.0, 4) * 0.15;
    
    // Capa 5: Highlands (áreas brillantes)
    let highlands = fbm(pos.x * 5.0, pos.y * 5.0, pos.z * 5.0, 3);
    let highland_bright = if highlands < 0.4 { 0.15 } else { 0.0 };
    
    // Capa 6: Iluminación (la luna no tiene atmósfera, luz dura)
    let light_dir = vec3(0.5, 0.5, 1.0).normalize();
    let light = fragment.normal.dot(&light_dir).max(0.0);
    let hard_light = if light > 0.1 { light } else { 0.0 };  // Sin luz difusa
    
    let final_gray = base_gray + crater_effect + maria_dark + rocky_texture + highland_bright;
    
    let r = (final_gray * hard_light).clamp(0.0, 1.0);
    let g = (final_gray * hard_light * 0.98).clamp(0.0, 1.0);  // Ligeramente menos verde
    let b = (final_gray * hard_light * 0.95).clamp(0.0, 1.0);  // Ligeramente menos azul
    
    Color::from_float(r, g, b)
}
