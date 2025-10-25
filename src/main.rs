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
use renderer::{render, render_with_alpha, create_viewport_matrix, create_model_matrix, Uniforms};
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
    
    // Cargar modelos
    let (vertices, faces) = load_obj("sphere.obj");
    let (ring_vertices, ring_faces) = load_obj("ring.obj");
    let (moon_vertices, moon_faces) = load_obj("moon.obj");
    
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
    
    let mut show_rings = false;
    let mut show_moon = false;
    
    let mut time = 0.0;
    
    println!("=== CONTROLES ===");
    println!("Presiona 1-5 para cambiar entre planetas:");
    println!("1: Sol (Estrella)");
    println!("2: Planeta Rocoso (Tierra)");
    println!("3: Gigante Gaseoso (Júpiter)");
    println!("4: Venus");
    println!("5: Neptuno");
    println!("");
    println!("EXTRAS (20 pts cada uno):");
    println!("R: Mostrar/Ocultar Anillos (para Júpiter)");
    println!("M: Mostrar/Ocultar Luna (para Tierra)");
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
        if window.is_key_pressed(Key::R, minifb::KeyRepeat::No) {
            show_rings = !show_rings;
            println!("Anillos: {}", if show_rings { "Activados" } else { "Desactivados" });
        }
        if window.is_key_pressed(Key::M, minifb::KeyRepeat::No) {
            show_moon = !show_moon;
            println!("Luna: {}", if show_moon { "Activada" } else { "Desactivada" });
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
        
        // Renderizar anillos para Júpiter (Gigante Gaseoso)
        if current_shader == 2 && show_rings {
            let ring_model_matrix = create_model_matrix(
                vec3(0.0, 0.0, 0.0),
                1.5,
                vec3(0.3, time * 0.5, 0.0), // Inclinación de 0.3 radianes
            );
            
            let ring_uniforms = Uniforms {
                model_matrix: ring_model_matrix,
                view_matrix,
                projection_matrix,
                viewport_matrix,
            };
            
            render_with_alpha(&mut framebuffer, &ring_vertices, &ring_faces, &ring_uniforms, ring_shader, time);
        }
        
        // Renderizar luna para Tierra (Planeta Rocoso)
        if current_shader == 1 && show_moon {
            let moon_orbit_angle = time * 0.3; // Órbita más lenta para verla mejor
            let moon_distance = 2.2; // Más cerca del planeta
            let moon_x = moon_orbit_angle.cos() * moon_distance;
            let moon_z = moon_orbit_angle.sin() * moon_distance;
            
            let moon_model_matrix = create_model_matrix(
                vec3(moon_x, 0.3, moon_z), // Elevada 0.3 para mejor visibilidad
                0.5, // Más grande para verla mejor
                vec3(0.0, time * 0.2, 0.0),
            );
            
            let moon_uniforms = Uniforms {
                model_matrix: moon_model_matrix,
                view_matrix,
                projection_matrix,
                viewport_matrix,
            };
            
            render(&mut framebuffer, &moon_vertices, &moon_faces, &moon_uniforms, moon_shader, time);
        }
        
        window
            .update_with_buffer(&framebuffer.buffer, WIDTH, HEIGHT)
            .unwrap();
    }
}
