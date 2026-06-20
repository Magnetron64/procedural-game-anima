use cgmath::{Matrix4, One, Quaternion, Vector3};
use sdl3::gpu::Buffer;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::*;
use std::path::Path;

#[derive(Clone)]
pub struct Model {
    pub pos: Vector3<f32>,
    pub scale: f32,
    pub rotation: Quaternion<f32>,
    pub location: String,
    pub vert_map: Vec<(f32, Vec<[f32; 4]>)>,
    pub indices: Vec<u32>,
}

impl Model {
    pub fn new(pos: Vector3<f32>, scale: f32, rotation: Quaternion<f32>, location: String) -> Self {
        let path = Path::new(location.as_str());

        let file = std::fs::read_to_string(path).expect("nigger");

        let mut vert_map: Vec<(f32, Vec<[f32; 4]>)> = vec![];

        let mut indices: Vec<u32> = vec![];

        let json: Value = serde_json::from_str(file.as_str()).unwrap();

        for (k, v) in json.as_object().unwrap() {
            let mut time = 0.0;
            let mut vpositions = vec![];
            if !k.contains("indices") {
                time = k.parse::<f32>().unwrap();
                if v.is_array() {
                    for v1 in v.as_array().unwrap() {
                        let mut vpos: [f32; 4] = [1.0; 4];
                        if v1.is_array() {
                            for (i, v2) in v1.as_array().unwrap().iter().enumerate() {
                                vpos[i] = v2.as_f64().unwrap() as f32;
                            }
                        }
                        vpositions.push(vpos);
                    }
                }
                vert_map.push((time, vpositions));
            } else {
                if v.is_array() {
                    for v1 in v.as_array().unwrap() {
                        indices.push(v1.as_number().unwrap().as_u64().unwrap() as u32);
                    }
                }
            }
        }

        Self {
            pos,
            scale,
            rotation,
            location,
            vert_map,
            indices,
        }
    }

    pub fn get_model_matrix(&self) -> Matrix4<f32> {
        Matrix4::one() * Matrix4::from_scale(self.scale) * Matrix4::from_translation(self.pos)
        // * Matrix4::from(self.rotation))
    }
}

pub struct GpuModel {
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub index_count: usize,
}

impl GpuModel {
    pub fn new(vertex_buffer: Buffer, index_buffer: Buffer, index_count: usize) -> Self {
        Self {
            vertex_buffer,
            index_buffer,
            index_count,
        }
    }
}
// pub fn interpolate(input: Vec<(f32, [f32; 4])>) -> Vec<(f32, [f32; 4])> {}
