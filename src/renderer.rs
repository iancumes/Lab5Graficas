// Módulo de renderizado - Pipeline completo
use crate::vertex::{Vertex, Fragment};
use crate::framebuffer::Framebuffer;
use crate::color::Color;
use nalgebra_glm::{Vec3, Vec4, Mat4, vec3, vec4};

pub struct Uniforms {
    pub model_matrix: Mat4,
    pub view_matrix: Mat4,
    pub projection_matrix: Mat4,
    pub viewport_matrix: Mat4,
}

pub fn vertex_shader(vertex: &Vertex, uniforms: &Uniforms) -> (Vec4, Vec3) {
    let pos = vec4(vertex.position.x, vertex.position.y, vertex.position.z, 1.0);
    let transformed = uniforms.viewport_matrix * uniforms.projection_matrix * uniforms.view_matrix * uniforms.model_matrix * pos;
    
    // Calcular posición mundial para shaders
    let world_pos4 = uniforms.model_matrix * pos;
    let world_pos = vec3(world_pos4.x, world_pos4.y, world_pos4.z);
    
    (transformed, world_pos)
}

fn barycentric(v0: &Vec3, v1: &Vec3, v2: &Vec3, p: &Vec3) -> (f32, f32, f32) {
    let denom = (v1.y - v2.y) * (v0.x - v2.x) + (v2.x - v1.x) * (v0.y - v2.y);
    if denom.abs() < 0.0001 {
        return (-1.0, -1.0, -1.0);
    }
    let w0 = ((v1.y - v2.y) * (p.x - v2.x) + (v2.x - v1.x) * (p.y - v2.y)) / denom;
    let w1 = ((v2.y - v0.y) * (p.x - v2.x) + (v0.x - v2.x) * (p.y - v2.y)) / denom;
    let w2 = 1.0 - w0 - w1;
    (w0, w1, w2)
}

fn rasterize_triangle(
    v0: &Fragment, 
    v1: &Fragment, 
    v2: &Fragment,
    w0: &Vec3,
    w1: &Vec3, 
    w2: &Vec3
) -> Vec<Fragment> {
    let mut fragments = Vec::new();
    
    let min_x = v0.position.x.min(v1.position.x).min(v2.position.x).floor() as i32;
    let max_x = v0.position.x.max(v1.position.x).max(v2.position.x).ceil() as i32;
    let min_y = v0.position.y.min(v1.position.y).min(v2.position.y).floor() as i32;
    let max_y = v0.position.y.max(v1.position.y).max(v2.position.y).ceil() as i32;
    
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = vec3(x as f32 + 0.5, y as f32 + 0.5, 0.0);
            let (bw0, bw1, bw2) = barycentric(&v0.position, &v1.position, &v2.position, &p);
            
            if bw0 >= 0.0 && bw1 >= 0.0 && bw2 >= 0.0 {
                let depth = bw0 * v0.depth + bw1 * v1.depth + bw2 * v2.depth;
                let normal = (v0.normal * bw0 + v1.normal * bw1 + v2.normal * bw2).normalize();
                let world_position = w0 * bw0 + w1 * bw1 + w2 * bw2;
                
                fragments.push(Fragment {
                    position: p,
                    normal,
                    depth,
                    world_position,
                });
            }
        }
    }
    
    fragments
}

pub fn render(
    framebuffer: &mut Framebuffer,
    vertices: &[Vertex],
    faces: &[[usize; 3]],
    uniforms: &Uniforms,
    shader_fn: fn(&Fragment, f32) -> Color,
    time: f32,
) {
    for face in faces {
        let v0 = &vertices[face[0]];
        let v1 = &vertices[face[1]];
        let v2 = &vertices[face[2]];
        
        let (pos0, world0) = vertex_shader(v0, uniforms);
        let (pos1, world1) = vertex_shader(v1, uniforms);
        let (pos2, world2) = vertex_shader(v2, uniforms);
        
        if pos0.w <= 0.0 || pos1.w <= 0.0 || pos2.w <= 0.0 {
            continue;
        }
        
        let ndc0 = vec3(pos0.x / pos0.w, pos0.y / pos0.w, pos0.z / pos0.w);
        let ndc1 = vec3(pos1.x / pos1.w, pos1.y / pos1.w, pos1.z / pos1.w);
        let ndc2 = vec3(pos2.x / pos2.w, pos2.y / pos2.w, pos2.z / pos2.w);
        
        let f0 = Fragment {
            position: ndc0,
            normal: v0.normal,
            depth: pos0.w,
            world_position: world0,
        };
        let f1 = Fragment {
            position: ndc1,
            normal: v1.normal,
            depth: pos1.w,
            world_position: world1,
        };
        let f2 = Fragment {
            position: ndc2,
            normal: v2.normal,
            depth: pos2.w,
            world_position: world2,
        };
        
        let fragments = rasterize_triangle(&f0, &f1, &f2, &world0, &world1, &world2);
        
        for fragment in fragments {
            let x = fragment.position.x as usize;
            let y = fragment.position.y as usize;
            
            if x < framebuffer.width && y < framebuffer.height {
                let color = shader_fn(&fragment, time);
                framebuffer.set_pixel(x, y, color.to_u32(), fragment.depth);
            }
        }
    }
}

pub fn create_viewport_matrix(width: f32, height: f32) -> Mat4 {
    Mat4::new(
        width / 2.0, 0.0, 0.0, width / 2.0,
        0.0, -height / 2.0, 0.0, height / 2.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    )
}

pub fn create_model_matrix(translation: Vec3, scale: f32, rotation: Vec3) -> Mat4 {
    let mut matrix = Mat4::identity();
    
    matrix = nalgebra_glm::scale(&matrix, &vec3(scale, scale, scale));
    matrix = nalgebra_glm::rotate(&matrix, rotation.x, &vec3(1.0, 0.0, 0.0));
    matrix = nalgebra_glm::rotate(&matrix, rotation.y, &vec3(0.0, 1.0, 0.0));
    matrix = nalgebra_glm::rotate(&matrix, rotation.z, &vec3(0.0, 0.0, 1.0));
    matrix = nalgebra_glm::translate(&matrix, &translation);
    
    matrix
}

pub fn render_with_alpha(
    framebuffer: &mut Framebuffer,
    vertices: &[Vertex],
    faces: &[[usize; 3]],
    uniforms: &Uniforms,
    shader_fn: fn(&Fragment, f32) -> (Color, f32),
    time: f32,
) {
    for face in faces {
        let v0 = &vertices[face[0]];
        let v1 = &vertices[face[1]];
        let v2 = &vertices[face[2]];
        
        let (pos0, world0) = vertex_shader(v0, uniforms);
        let (pos1, world1) = vertex_shader(v1, uniforms);
        let (pos2, world2) = vertex_shader(v2, uniforms);
        
        if pos0.w <= 0.0 || pos1.w <= 0.0 || pos2.w <= 0.0 {
            continue;
        }
        
        let ndc0 = vec3(pos0.x / pos0.w, pos0.y / pos0.w, pos0.z / pos0.w);
        let ndc1 = vec3(pos1.x / pos1.w, pos1.y / pos1.w, pos1.z / pos1.w);
        let ndc2 = vec3(pos2.x / pos2.w, pos2.y / pos2.w, pos2.z / pos2.w);
        
        let f0 = Fragment {
            position: ndc0,
            normal: v0.normal,
            depth: pos0.w,
            world_position: world0,
        };
        let f1 = Fragment {
            position: ndc1,
            normal: v1.normal,
            depth: pos1.w,
            world_position: world1,
        };
        let f2 = Fragment {
            position: ndc2,
            normal: v2.normal,
            depth: pos2.w,
            world_position: world2,
        };
        
        let fragments = rasterize_triangle(&f0, &f1, &f2, &world0, &world1, &world2);
        
        for fragment in fragments {
            let x = fragment.position.x as usize;
            let y = fragment.position.y as usize;
            
            if x < framebuffer.width && y < framebuffer.height {
                let (color, alpha) = shader_fn(&fragment, time);
                framebuffer.set_pixel_with_alpha(x, y, color.to_u32(), alpha, fragment.depth);
            }
        }
    }
}
