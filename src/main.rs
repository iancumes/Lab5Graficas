mod color;
mod framebuffer;
mod vertex;
mod noise;
mod shaders;
mod obj_loader;
mod renderer;

use nalgebra_glm::{look_at, perspective, vec3};
use minifb::{Key, Window, WindowOptions};
use std::f32::consts::PI;

use framebuffer::Framebuffer;
use obj_loader::load_obj;
use renderer::{render, create_viewport_matrix, create_model_matrix, Uniforms};
use shaders::*;
use vertex::Fragment;
use color::Color;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const FOV: f32 = 45.0 * PI / 180.0;
const NEAR: f32 = 0.1;
const FAR: f32 = 1000.0;

// ===== MAIN =====

fn main() {
    let mut window = Window::new(
        "Solar System - Lab 5 Gráficas",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();

    window.limit_update_rate(Some(std::time::Duration::from_micros(16600)));

    let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT);
    
    // Cargar modelo de esfera
    let (vertices, faces) = load_obj("sphere.obj");
    
    // Configurar matrices de proyección y vista
    let projection_matrix = perspective(
        WIDTH as f32 / HEIGHT as f32,
        FOV,
        NEAR,
        FAR,
    );
    
    let view_matrix = look_at(
        &vec3(0.0, 0.0, 5.0),
        &vec3(0.0, 0.0, 0.0),
        &vec3(0.0, 1.0, 0.0),
    );
    
    let viewport_matrix = create_viewport_matrix(WIDTH as f32, HEIGHT as f32);
    
    let mut current_shader = 0;
    let shader_names = ["Sol (Estrella)", "Planeta Rocoso (Tierra)", "Gigante Gaseoso (Júpiter)", "Venus", "Neptuno"];
    
    let mut time = 0.0;
    
    println!("=== CONTROLES ===");
    println!("Presiona 1-5 para cambiar entre planetas:");
    println!("1: Sol (Estrella)");
    println!("2: Planeta Rocoso (Tierra)");
    println!("3: Gigante Gaseoso (Júpiter)");
    println!("4: Venus");
    println!("5: Neptuno");
    println!("ESC: Salir");
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Control de teclado
        if window.is_key_pressed(Key::Key1, minifb::KeyRepeat::No) {
            current_shader = 0;
            println!("Shader actual: {}", shader_names[current_shader]);
        }
        if window.is_key_pressed(Key::Key2, minifb::KeyRepeat::No) {
            current_shader = 1;
            println!("Shader actual: {}", shader_names[current_shader]);
        }
        if window.is_key_pressed(Key::Key3, minifb::KeyRepeat::No) {
            current_shader = 2;
            println!("Shader actual: {}", shader_names[current_shader]);
        }
        if window.is_key_pressed(Key::Key4, minifb::KeyRepeat::No) {
            current_shader = 3;
            println!("Shader actual: {}", shader_names[current_shader]);
        }
        if window.is_key_pressed(Key::Key5, minifb::KeyRepeat::No) {
            current_shader = 4;
            println!("Shader actual: {}", shader_names[current_shader]);
        }
        
        time += 0.016;
        
        framebuffer.clear(0x000000);
        
        let model_matrix = create_model_matrix(
            vec3(0.0, 0.0, 0.0),
            1.5,
            vec3(0.0, time * 0.5, 0.0),
        );
        
        let uniforms = Uniforms {
            model_matrix,
            view_matrix,
            projection_matrix,
            viewport_matrix,
        };
        
        let shader_fn: fn(&Fragment, f32) -> Color = match current_shader {
            0 => sun_shader,
            1 => rocky_planet_shader,
            2 => gas_giant_shader,
            3 => venus_shader,
            4 => neptune_shader,
            _ => sun_shader,
        };
        
        render(&mut framebuffer, &vertices, &faces, &uniforms, shader_fn, time);
        
        window
            .update_with_buffer(&framebuffer.buffer, WIDTH, HEIGHT)
            .unwrap();
    }
}
