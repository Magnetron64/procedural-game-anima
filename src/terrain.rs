use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

use cgmath::{InnerSpace, MetricSpace, Vector3, Zero};
use fastrand::f32;
use noiselib::{perlin::perlin_noise_2d, simplex::simplex_noise_2d, uniform::UniformRandomGen};
use sdl3::libc::rand;

const CHUNK_SIZE: i32 = 16;

#[derive(Clone)]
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
        let neighbours_base = &get_base_neighbour_offsets();
        let quads_base = &get_quad_layout_offsets();
        for i in 0..self.chunks.len() {
            let mut neighbouring_chunks: Vec<Chunk> = vec![];

            let chunk = &self.chunks[i];
            for base in neighbours_base {
                let seek_chunk = chunk.pos + (base * (chunk.size) as i32);
                let ni = self.chunks.binary_search_by(|s| {
                    s.pos
                        .x
                        .cmp(&seek_chunk.x)
                        .then(s.pos.y.cmp(&seek_chunk.y).then(s.pos.z.cmp(&seek_chunk.z)))
                });
                if ni.is_ok() && ni.ok().is_some() {
                    let neighbouring_chunk = self.chunks[ni.ok().unwrap()].clone();
                    neighbouring_chunks.push(neighbouring_chunk);
                }
            }

            // println!("{:?}", adjacent_voxels);
            let chunk = &mut self.chunks[i];

            chunk.update_rendering(neighbouring_chunks, neighbours_base, quads_base);
        }
    }
    pub fn generate(&mut self) {
        let terrain_size = 6;
        let size = CHUNK_SIZE;
        for x in 0..terrain_size {
            for y in 0..terrain_size {
                for z in 0..terrain_size {
                    let mut chunk = Chunk::new(size, Vector3::new(x * size, y * size, z * size));
                    chunk.generate(self.seed);
                    self.chunks.push(chunk);
                }
            }
        }

        self.update_all();
    }
}

#[derive(Clone, Debug)]
//WARNING allocating neighbours to every chunks causes out of memory. Store neighbours as indexes into global/parent array ?
pub struct Chunk {
    size: i32,
    pos: Vector3<i32>,
    voxels: Vec<Voxel>,
    // neighbours: Vec<Chunk>,
    pub vertices: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl Chunk {
    pub fn new(size: i32, chunk_pos: Vector3<i32>) -> Self {
        Self {
            size,
            pos: chunk_pos,
            voxels: vec![],
            // neighbours: vec![],
            vertices: vec![],
            indices: vec![],
        }
    }

    pub fn generate(&mut self, seed: u32) {
        let mut rng = UniformRandomGen::new(seed);
        let d = 0.1;
        let x_offset = (5000.0);
        let z_offset = (5000.0);
        for x in 0..self.size {
            for y in 0..self.size {
                for z in 0..self.size {
                    let c_pos = Vector3::new(x, y, z) + self.pos;

                    if (y as f32 + self.pos.y as f32)
                        <= (self.size as f32
                            * perlin_noise_2d(
                                &mut rng,
                                ((x as f32 + self.pos.x as f32) * 0.005) - x_offset,
                                ((z as f32 + self.pos.z as f32) * 0.005) - z_offset,
                                seed,
                            )
                            * 4.0)
                    {
                        let pos = c_pos.cast().unwrap()
                            + Vector3::new(
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                                fastrand::f32() * fastrand::f32() - (fastrand::f32() * 0.5),
                            );

                        let voxel = Voxel::new(Some(pos), c_pos, None, 1);

                        self.voxels.push(voxel);
                    } else { //TODO add full voxelspace
                        // let voxel = Voxel::new(None, c_pos, None, 0);

                        // self.voxels.push(voxel);
                    }
                }
            }
        }
    }

    pub fn update_rendering(
        &mut self,
        neighbours: Vec<Chunk>,
        neighbours_base: &Vec<Vector3<i32>>,
        quads_base: &Vec<Vec<Vector3<i32>>>,
    ) {
        let mut surface = vec![];

        for voxel in &self.voxels {
            let mut found_neighbours = vec![];
            for voxel_base in neighbours_base {
                let seek_voxel = voxel.voxel_pos + voxel_base;
                let to_local = voxel.voxel_pos - self.pos;

                if to_local.x % (self.size as i32 - 1) == 0
                    || to_local.y % (self.size as i32 - 1) == 0
                    || to_local.z % (self.size as i32 - 1) == 0
                {
                    for neighbouring_chunk in &neighbours {
                        let adjacent_voxel = neighbouring_chunk.voxels.binary_search_by(|s| {
                            s.voxel_pos.x.cmp(&seek_voxel.x).then(
                                s.voxel_pos
                                    .y
                                    .cmp(&seek_voxel.y)
                                    .then(s.voxel_pos.z.cmp(&seek_voxel.z)),
                            )
                        });

                        if adjacent_voxel.is_ok() && adjacent_voxel.ok().is_some() {
                            found_neighbours.push(voxel_base);
                        }
                    }
                }

                let neighbour_voxel = self.voxels.binary_search_by(|s| {
                    s.voxel_pos.x.cmp(&seek_voxel.x).then(
                        s.voxel_pos
                            .y
                            .cmp(&seek_voxel.y)
                            .then(s.voxel_pos.z.cmp(&seek_voxel.z)),
                    )
                });
                if neighbour_voxel.is_ok() && neighbour_voxel.ok().is_some() {
                    found_neighbours.push(voxel_base);
                }
            }

            if found_neighbours.len() < neighbours_base.len() {
                let normal = -found_neighbours
                    .iter()
                    .fold(Vector3::zero(), |acc, &s| {
                        Vector3::new(acc.x as f32, acc.y as f32, acc.z as f32)
                            + Vector3::new(s.x as f32, s.y as f32, s.z as f32)
                    })
                    .normalize();
                surface.push(voxel.update_normal(normal));
            }
        }

        let mut surface_map: HashMap<Vector3<i32>, _> = HashMap::new();

        for (v, k) in surface.iter().enumerate() {
            surface_map.insert(k.voxel_pos, (v as u32, k.normal));
        }

        let mut processed = vec![];

        if !surface.is_empty() {
            self.make_quads_recursive(&surface, &quads_base, &surface_map, &mut processed, 0);
            self.vertices.extend(
                surface
                    .iter()
                    .filter(|v| v.pos.is_some())
                    .map(|v| v.pos.unwrap())
                    .collect::<Vec<[f32; 4]>>(),
            );
        }
    }

    pub fn make_quads_recursive(
        &mut self,
        surface: &Vec<Voxel>,
        neighbour_quads: &Vec<Vec<Vector3<i32>>>,
        surface_map: &HashMap<Vector3<i32>, (u32, Option<Vector3<f32>>)>,
        processed: &mut Vec<usize>,
        i: usize,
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
                    self.indices.push(i as u32);
                    self.indices.push(neighbours[0].0);
                    self.indices.push(neighbours[1].0);
                } else {
                    self.indices.push(neighbours[1].0);
                    self.indices.push(neighbours[0].0);
                    self.indices.push(i as u32);
                }

                if i12_n.dot(cross_v_g.cast().unwrap()) > 0.0 {
                    self.indices.push(i as u32);
                    self.indices.push(neighbours[1].0);
                    self.indices.push(neighbours[2].0);
                } else {
                    self.indices.push(neighbours[2].0);
                    self.indices.push(neighbours[1].0);
                    self.indices.push(i as u32);
                }

                for neighbour in neighbours {
                    if !processed.contains(&(neighbour.0 as usize)) {
                        self.make_quads_recursive(
                            surface,
                            &neighbour_quads,
                            surface_map,
                            processed,
                            neighbour.0 as usize,
                        );
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Voxel {
    pub pos: Option<[f32; 4]>,
    pub material: u32,
    pub voxel_pos: Vector3<i32>,
    pub normal: Option<Vector3<f32>>,
    // pub neighbours: Vec<Voxel>,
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
            // neighbours: vec![],
        }
    }

    pub fn update_normal(&self, normal: Vector3<f32>) -> Self {
        Self {
            pos: self.pos,
            material: self.material,
            voxel_pos: self.voxel_pos,
            normal: Some(normal),
            // neighbours: vec![],
        }
    }
}

pub fn get_base_neighbour_offsets() -> Vec<Vector3<i32>> {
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
    neighbours_base
    //
    // vec![
    //     Vector3::new(1, 0, 0),
    //     Vector3::new(-1, 0, 0),
    //     Vector3::new(0, 1, 0),
    //     Vector3::new(0, -1, 0),
    //     Vector3::new(0, 0, 1),
    //     Vector3::new(0, 0, -1),
    //     Vector3::new(1, 1, 0),
    //     Vector3::new(1, -1, 0),
    //     Vector3::new(-1, 1, 0),
    //     Vector3::new(-1, -1, 0),
    //     Vector3::new(1, 0, 1),
    //     Vector3::new(1, 0, -1),
    //     Vector3::new(-1, 0, 1),
    //     Vector3::new(-1, 0, -1),
    //     Vector3::new(0, 1, 1),
    //     Vector3::new(0, 1, -1),
    //     Vector3::new(0, -1, 1),
    //     Vector3::new(0, -1, -1),
    //     Vector3::new(1, 1, 1),
    //     Vector3::new(1, 1, -1),
    //     Vector3::new(1, -1, 1),
    //     Vector3::new(1, -1, -1),
    //     Vector3::new(-1, 1, 1),
    //     Vector3::new(-1, 1, -1),
    //     Vector3::new(-1, -1, 1),
    //     Vector3::new(-1, -1, -1),
    // ]
}

pub fn get_quad_layout_offsets() -> Vec<Vec<Vector3<i32>>> {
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

    neighbour_quads
}
