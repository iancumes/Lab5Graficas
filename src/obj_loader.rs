// Módulo para cargar archivos OBJ
use crate::vertex::Vertex;
use nalgebra_glm::vec3;

pub fn load_obj(filename: &str) -> (Vec<Vertex>, Vec<[usize; 3]>) {
    let content = std::fs::read_to_string(filename)
        .expect(&format!("No se pudo leer el archivo OBJ: {}", filename));
    
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut faces = Vec::new();
    
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        
        match parts[0] {
            "v" if parts.len() >= 4 => {
                let x: f32 = parts[1].parse().unwrap();
                let y: f32 = parts[2].parse().unwrap();
                let z: f32 = parts[3].parse().unwrap();
                positions.push(vec3(x, y, z));
            },
            "vn" if parts.len() >= 4 => {
                let x: f32 = parts[1].parse().unwrap();
                let y: f32 = parts[2].parse().unwrap();
                let z: f32 = parts[3].parse().unwrap();
                normals.push(vec3(x, y, z));
            },
            "f" if parts.len() >= 4 => {
                let parse_index = |s: &str| -> usize {
                    s.split('/').next().unwrap().parse::<usize>().unwrap() - 1
                };
                let v0 = parse_index(parts[1]);
                let v1 = parse_index(parts[2]);
                let v2 = parse_index(parts[3]);
                faces.push([v0, v1, v2]);
            },
            _ => {}
        }
    }
    
    let mut vertices = Vec::new();
    for pos in &positions {
        vertices.push(Vertex {
            position: *pos,
            normal: pos.normalize(),
        });
    }
    
    (vertices, faces)
}
