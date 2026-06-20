use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

use cgmath::{InnerSpace, MetricSpace, Vector3, Zero};
use fastrand::f32;
use noiselib::{perlin::perlin_noise_2d, simplex::simplex_noise_2d, uniform::UniformRandomGen};
use sdl3::libc::rand;

#[derive(Clone)]
//TODO add a neighbouring chunk test
pub struct Terrain {
    pub chunks: Vec<Chunk>,
    pub seed: u32,
}

impl Terrain {
    pub fn new() -> Self {
        Self {
            chunks: vec![],
            seed: fastrand::u32(0..999999999),
        }
    }

    pub fn update_all(&mut self) {
        let neighbours_base: Vec<Vector3<i32>> = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(-1, 0, 0),
            Vector3::new(0, 1, 0),
            Vector3::new(0, -1, 0),
            Vector3::new(0, 0, 1),
            Vector3::new(0, 0, -1),
            Vector3::new(1, 1, 1),
            Vector3::new(1, 1, -1),
            Vector3::new(1, -1, 1),
            Vector3::new(1, -1, -1),
            Vector3::new(-1, 1, 1),
            Vector3::new(-1, 1, -1),
            Vector3::new(-1, -1, 1),
            Vector3::new(-1, -1, -1),
            Vector3::new(1, 0, 1),
            Vector3::new(-1, 0, 1),
            Vector3::new(1, 0, -1),
            Vector3::new(-1, 0, -1),
        ];

        for i in 0..self.chunks.len() {
            let mut adjacent_voxels: Vec<Voxel> = vec![];

            let chunk = &self.chunks[i];
            for base in &neighbours_base {
                let seek_chunk = chunk.pos + (base * chunk.size as i32);
                let ni = self.chunks.binary_search_by(|s| {
                    s.pos
                        .x
                        .cmp(&seek_chunk.x)
                        .then(s.pos.y.cmp(&seek_chunk.y).then(s.pos.z.cmp(&seek_chunk.z)))
                });
                if ni.is_ok() && ni.ok().is_some() {
                    let neighbouring_chunk = &self.chunks[ni.ok().unwrap()];

                    for voxel_base in &neighbours_base {
                        for voxel in &chunk.voxels {
                            if voxel.pos.is_some() {
                                let pos = Vector3::new(
                                    voxel.pos.unwrap()[0] as i32,
                                    voxel.pos.unwrap()[1] as i32,
                                    voxel.pos.unwrap()[2] as i32,
                                );
                                if pos.x as i32 % chunk.size as i32 == 0
                                    || pos.y as i32 % chunk.size as i32 == 0
                                    || pos.z as i32 % chunk.size as i32 == 0
                                {
                                    println!("{:?}", pos);
                                    let seek_voxel = pos + voxel_base;

                                    let adjacent_voxel =
                                        neighbouring_chunk.voxels.binary_search_by(|s| {
                                            if s.pos.is_some() {
                                                let pos_s = Vector3::new(
                                                    s.pos.unwrap()[0] as i32,
                                                    s.pos.unwrap()[1] as i32,
                                                    s.pos.unwrap()[2] as i32,
                                                );

                                                pos_s.x.cmp(&seek_voxel.x).then(
                                                    pos_s
                                                        .y
                                                        .cmp(&seek_voxel.y)
                                                        .then(pos_s.z.cmp(&seek_voxel.z)),
                                                )
                                            } else {
                                                return Ordering::Less;
                                            }
                                        });

                                    if adjacent_voxel.is_ok() && adjacent_voxel.ok().is_some() {
                                        adjacent_voxels.push(
                                            neighbouring_chunk.voxels[adjacent_voxel.ok().unwrap()]
                                                .clone(),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // println!("{:?}", adjacent_voxels);

            self.update_chunk(i, &adjacent_voxels);
        }
    }
    pub fn generate(&mut self) {
        let terrain_size = 2;
        let size = 16;
        for x in 0..=terrain_size {
            for y in 0..=terrain_size {
                for z in 0..=terrain_size {
                    self.generate_chunk(Vector3::new(x * size, y * size, z * size), size);
                }
            }
        }
        self.update_all();
    }

    pub fn generate_chunk(&mut self, chunk_pos: Vector3<i32>, size: i32) {
        let mut rng = UniformRandomGen::new(self.seed);
        let d = 0.1;
        let mut full_grid = vec![];
        let x_offset = (5000.0);
        let z_offset = (5000.0);
        //TODO all of the above as arguments !
        for x in 0..=size {
            for y in 0..=size {
                for z in 0..=size {
                    if (y as f32 + chunk_pos.y as f32)
                        <= (size as f32
                            * perlin_noise_2d(
                                &mut rng,
                                ((x as f32 + chunk_pos.x as f32) * 0.008) - x_offset,
                                ((z as f32 + chunk_pos.z as f32) * 0.008) - z_offset,
                                self.seed,
                            )
                            * 8.0)
                    {
                        let c_pos = Vector3::new(x, y, z) + chunk_pos;

                        let pos = c_pos.cast().unwrap()
                            + Vector3::new(
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                            );

                        let voxel = Voxel::new(Some(pos), c_pos, None, 1);

                        full_grid.push(voxel);
                    }
                }
            }
        }

        self.chunks
            .push(Chunk::new(size as u32, chunk_pos, full_grid));
    }

    pub fn update_chunk(&mut self, index: usize, adjacent: &Vec<Voxel>) {
        let neighbours_base = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(-1, 0, 0),
            Vector3::new(0, 1, 0),
            Vector3::new(0, -1, 0),
            Vector3::new(0, 0, 1),
            Vector3::new(0, 0, -1),
            Vector3::new(1, 1, 1),
            Vector3::new(1, 1, -1),
            Vector3::new(1, -1, 1),
            Vector3::new(1, -1, -1),
            Vector3::new(-1, 1, 1),
            Vector3::new(-1, 1, -1),
            Vector3::new(-1, -1, 1),
            Vector3::new(-1, -1, -1),
            Vector3::new(1, 0, 1),
            Vector3::new(-1, 0, 1),
            Vector3::new(1, 0, -1),
            Vector3::new(-1, 0, -1),
        ];
        let mut surface = vec![];

        let voxels = &self.chunks[index].voxels;

        let mut combined_voxels = vec![];

        combined_voxels.extend(voxels);
        combined_voxels.extend(adjacent);

        //TODO include, the edge voxels of neighbouring chunks !!!
        for i in 0..voxels.len() {
            let current_voxel = &voxels[i];
            let mut neighbours = vec![];
            for neighbour in &neighbours_base {
                let val = &(current_voxel.voxel_pos + neighbour);
                if combined_voxels
                    .binary_search_by(|s| {
                        s.voxel_pos
                            .x
                            .cmp(&val.x)
                            .then(s.voxel_pos.y.cmp(&val.y).then(s.voxel_pos.z.cmp(&val.z)))
                    })
                    .is_ok()
                {
                    neighbours.push(neighbour);
                }
            }

            if neighbours.len() < neighbours_base.len() {
                let normal = -neighbours
                    .iter()
                    .fold(Vector3::zero(), |acc, &s| {
                        Vector3::new(acc.x as f32, acc.y as f32, acc.z as f32)
                            + Vector3::new(s.x as f32, s.y as f32, s.z as f32)
                    })
                    .normalize();
                surface.push(current_voxel.update_normal(normal));
            }
        }

        // let surface_size = surface.len() as u32 - 1;
        // println!("surface: {:?}", surface_size);

        //East +x, West -x, South z, North -z, Up y, Down -y
        let neighbours_quad_east_up = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, 1, 0),
            Vector3::new(0, 1, 0),
        ];
        let neighbours_quad_south_up = vec![
            Vector3::new(0, 0, 1),
            Vector3::new(0, 1, 1),
            Vector3::new(0, 1, 0),
        ];
        let neighbours_quad_up = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, 0, 1),
            Vector3::new(0, 0, 1),
        ];

        // X/Z plane rotations
        let neighbours_quad_north_up = vec![
            Vector3::new(0, 0, -1),
            Vector3::new(0, 1, -1),
            Vector3::new(0, 1, 0),
        ];
        let neighbours_quad_east_down = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, -1, 0),
            Vector3::new(0, -1, 0),
        ];
        let neighbours_quad_west_up = vec![
            Vector3::new(-1, 0, 0),
            Vector3::new(-1, 1, 0),
            Vector3::new(0, 1, 0),
        ];
        let neighbours_quad_south_down = vec![
            Vector3::new(0, 0, 1),
            Vector3::new(0, -1, 1),
            Vector3::new(0, -1, 0),
        ];

        // Slant patterns (all 12 unique rotations)
        let neighbours_quad_slant = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(0, 1, 1),
        ];
        let neighbours_quad_slant_opp = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, -1, 1),
            Vector3::new(0, -1, 1),
        ];
        let neighbours_quad_slant_rot = vec![
            Vector3::new(1, 1, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(0, 0, 1),
        ];
        let neighbours_quad_slant_rot_opp = vec![
            Vector3::new(1, -1, 0),
            Vector3::new(1, -1, 1),
            Vector3::new(0, 0, 1),
        ];
        let neighbours_quad_slant_corner = vec![
            Vector3::new(1, 1, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(0, 1, 1),
        ];
        let neighbours_quad_slant_corner_opp = vec![
            Vector3::new(1, -1, 0),
            Vector3::new(1, -1, -1),
            Vector3::new(0, -1, -1),
        ];
        let neighbours_quad_slant_xz = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(-1, 1, 1),
        ];
        let neighbours_quad_slant_xz_opp = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, -1, -1),
            Vector3::new(-1, -1, -1),
        ];

        // Bump/corner patterns (8 unique rotations)
        let neighbours_quad_bump_corner_inward = vec![
            Vector3::new(1, 1, 0),
            Vector3::new(1, 0, 1),
            Vector3::new(0, 1, 1),
        ];
        let neighbours_quad_bump_corner = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(0, 0, 1),
        ];
        let neighbours_quad_bump_corner_yz = vec![
            Vector3::new(0, 1, 0),
            Vector3::new(1, 1, 1),
            Vector3::new(1, 0, 1),
        ];
        let neighbours_quad_bump_corner_xy_opp = vec![
            Vector3::new(1, 0, 0),
            Vector3::new(-1, 1, 0),
            Vector3::new(-1, 0, 1),
        ];
        let neighbours_quad_bump_corner_neg = vec![
            Vector3::new(-1, 0, 0),
            Vector3::new(-1, -1, -1),
            Vector3::new(0, 0, -1),
        ];
        let neighbours_quad_bump_corner_yneg = vec![
            Vector3::new(0, -1, 0),
            Vector3::new(1, -1, -1),
            Vector3::new(1, 0, -1),
        ];
        let neighbours_quad_bump_corner_zneg = vec![
            Vector3::new(0, 0, -1),
            Vector3::new(0, 1, -1),
            Vector3::new(1, 1, 0),
        ];
        let neighbours_quad_bump_corner_full_neg = vec![
            Vector3::new(-1, -1, 0),
            Vector3::new(-1, 0, -1),
            Vector3::new(0, -1, -1),
        ];
        let neighbour_quads = vec![
            neighbours_quad_east_up,
            neighbours_quad_south_up,
            neighbours_quad_up,
            neighbours_quad_slant,
            neighbours_quad_slant_rot,
            neighbours_quad_slant_opp,
            neighbours_quad_slant_rot_opp,
            neighbours_quad_slant_corner,
            neighbours_quad_north_up,
            neighbours_quad_east_down,
            neighbours_quad_west_up,
            neighbours_quad_south_down,
            neighbours_quad_slant_corner_opp,
            neighbours_quad_slant_xz,
            neighbours_quad_slant_xz_opp,
            neighbours_quad_bump_corner_inward,
            neighbours_quad_bump_corner,
            neighbours_quad_bump_corner_yz,
            neighbours_quad_bump_corner_xy_opp,
            neighbours_quad_bump_corner_neg,
            neighbours_quad_bump_corner_yneg,
            neighbours_quad_bump_corner_zneg,
            neighbours_quad_bump_corner_full_neg,
        ];

        let mut surface_map: HashMap<Vector3<i32>, _> = HashMap::new();

        for (v, k) in surface.iter().enumerate() {
            surface_map.insert(k.voxel_pos, (v as u32, k.normal));
        }

        let mut processed = vec![];

        if !surface.is_empty() {
            self.make_quad(
                &surface,
                &neighbour_quads,
                &surface_map,
                &mut processed,
                0,
                index,
            );

            self.chunks[index].vertices.extend(surface);
        }
    }

    pub fn make_quad(
        &mut self,
        surface: &Vec<Voxel>,
        neighbour_quads: &Vec<Vec<Vector3<i32>>>,
        surface_map: &HashMap<Vector3<i32>, (u32, Option<Vector3<f32>>)>,
        processed: &mut Vec<usize>,
        i: usize,
        index: usize,
    ) {
        let current_pos = surface[i].voxel_pos;
        let current_normal = surface[i].normal;

        for quad in neighbour_quads {
            let mut neighbours = vec![];
            for position in quad {
                let quad_vertex_pos = current_pos + position;
                let neighbour = surface_map.get(&quad_vertex_pos);
                if neighbour.is_some() {
                    neighbours.push((neighbour.unwrap().0, neighbour.unwrap().1, quad_vertex_pos));
                }
            }

            if neighbours.len() == 3 {
                processed.push(i);
                //TODO fix normals, by obtaining them from the neighbours
                let i01_n =
                    (current_normal.unwrap() + neighbours[0].1.unwrap() + neighbours[1].1.unwrap())
                        .normalize();
                let i12_n =
                    (current_normal.unwrap() + neighbours[1].1.unwrap() + neighbours[2].1.unwrap())
                        .normalize();

                let a = current_pos;
                let b = neighbours[0].2;
                let c = neighbours[1].2;
                let d = neighbours[2].2;

                let u = b - a;
                let v = c - a;
                let g = d - a;
                let cross_u_v = u.cross(v);
                let cross_v_g = v.cross(g);

                if i01_n.dot(cross_u_v.cast().unwrap()) > 0.0 {
                    self.chunks[index].indices.push(i as u32);
                    self.chunks[index].indices.push(neighbours[0].0);
                    self.chunks[index].indices.push(neighbours[1].0);
                } else {
                    self.chunks[index].indices.push(neighbours[1].0);
                    self.chunks[index].indices.push(neighbours[0].0);
                    self.chunks[index].indices.push(i as u32);
                }

                if i12_n.dot(cross_v_g.cast().unwrap()) > 0.0 {
                    self.chunks[index].indices.push(i as u32);
                    self.chunks[index].indices.push(neighbours[1].0);
                    self.chunks[index].indices.push(neighbours[2].0);
                } else {
                    self.chunks[index].indices.push(neighbours[2].0);
                    self.chunks[index].indices.push(neighbours[1].0);
                    self.chunks[index].indices.push(i as u32);
                }

                for neighbour in neighbours {
                    if !processed.contains(&(neighbour.0 as usize)) {
                        self.make_quad(
                            surface,
                            &neighbour_quads,
                            surface_map,
                            processed,
                            neighbour.0 as usize,
                            index,
                        );
                    }
                }
            }
        }
    }
}
#[derive(Clone)]

pub struct Chunk {
    size: u32,
    pos: Vector3<i32>,
    voxels: Vec<Voxel>,
    pub vertices: Vec<Voxel>,
    pub indices: Vec<u32>,
}

impl Chunk {
    pub fn new(size: u32, chunk_pos: Vector3<i32>, voxels: Vec<Voxel>) -> Self {
        Self {
            size,
            pos: chunk_pos,
            voxels,
            vertices: vec![],
            indices: vec![],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Voxel {
    pub pos: Option<[f32; 4]>,
    pub material: u32,
    pub voxel_pos: Vector3<i32>,
    pub normal: Option<Vector3<f32>>,
}

impl Voxel {
    pub fn new(
        pos: Option<Vector3<f32>>,
        voxel_pos: Vector3<i32>,
        normal: Option<Vector3<f32>>,
        material: u32,
    ) -> Self {
        let mut spos = None;
        if pos.is_some() {
            spos = Some([pos.unwrap().x, pos.unwrap().y, pos.unwrap().z, 1.0]);
        }
        Self {
            pos: spos,
            material,
            voxel_pos,
            normal,
        }
    }

    pub fn update_normal(&self, normal: Vector3<f32>) -> Self {
        Self {
            pos: self.pos,
            material: self.material,
            voxel_pos: self.voxel_pos,
            normal: Some(normal),
        }
    }
}
