use core::f64;
use noise::{NoiseFn, Perlin};

use crate::vertex::{VERTICES, Vertex};

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub counts: [i32; 3],
}

/*
    X   16
    Y   16
    Z   17

    Chunk:   16 * 16 * 16
*/
pub const SIDE: usize = 32;

const SCALE: f64 = 15.0;
const BASE: f64 = 8.0;
const AMPLITUDE: f64 = 6.0;

fn height(perlin_noise: &Perlin, x: i64, z: i64) -> usize {
    let (x, z) = (x as f64, z as f64);
    let k = f64::consts::FRAC_1_SQRT_2 / SCALE;
    let value = perlin_noise.get([(x - z) * k, (x + z) * k]);
    (BASE + AMPLITUDE * value).round().clamp(1.0, SIDE as f64) as usize
}

pub struct Chunk {
    blocks: [[[bool; SIDE]; SIDE]; SIDE],
}

impl Chunk {
    pub fn generate(noise: &Perlin, [cx, cz]: [i64; 2]) -> Chunk {
        let mut chunk = Self::empty();

        for z in 0..SIDE {
            for x in 0..SIDE {
                // random heights
                let h = height(
                    &noise,
                    cx * SIDE as i64 + x as i64, // world_x = chunk_x * 16 + local_x;
                    cz * SIDE as i64 + z as i64, // world_z = chunk_z * 16 + local_z;
                );
                for y in 0..h {
                    chunk.blocks[y][z][x] = true;
                }
            }
        }

        chunk
    }

    pub fn empty() -> Self {
        Self {
            blocks: [[[false; SIDE]; SIDE]; SIDE],
        }
    }

    // whether Solid Block exists at (x, y, z);
    pub fn solid_block_exists(&self, x: i32, y: i32, z: i32) -> bool {
        let inside = 0..SIDE as i32;
        if !inside.contains(&x) || !inside.contains(&y) || !inside.contains(&z) {
            return false;
        }
        self.blocks[y as usize][z as usize][x as usize]
    }

    pub fn mesh_with_neighbors(&self, outside: impl Fn(i32, i32, i32) -> bool) -> Mesh {
        let mut top = Vec::new();
        let mut sides = Vec::new();
        let mut dirt = Vec::new();

        for y in 0..SIDE as i32 {
            for z in 0..SIDE as i32 {
                for x in 0..SIDE as i32 {
                    if !self.solid_block_exists(x, y, z) {
                        continue;
                    }

                    let surface = !self.solid_block_exists(x, y + 1, z);

                    if surface {
                        for &[vx, vy, vz, u, v] in &VERTICES[0..6] {
                            top.push([vx + x as f32, vy + y as f32, vz + z as f32, u, v]);
                        }
                    }

                    for (first, dx, dz) in [(6, 0, 1), (12, 0, -1), (18, 1, 0), (24, -1, 0)] {
                        let (nx, nz) = (x + dx, z + dz);
                        let inside = 0..SIDE as i32;

                        let covered = if inside.contains(&nx) && inside.contains(&nz) {
                            self.solid_block_exists(nx, y, nz)
                        } else {
                            outside(nx, y, nz)
                        };

                        if covered {
                            continue;
                        }

                        let group = if surface { &mut sides } else { &mut dirt };

                        for &[vx, vy, vz, u, v] in &VERTICES[first..first + 6] {
                            group.push([vx + x as f32, vy + y as f32, vz + z as f32, u, v]);
                        }
                    }

                    if !self.solid_block_exists(x, y - 1, z) {
                        for &[vx, vy, vz, u, v] in &VERTICES[30..36] {
                            dirt.push([vx + x as f32, vy + y as f32, vz + z as f32, u, v]);
                        }
                    }
                }
            }
        }

        let counts = [top.len() as i32, sides.len() as i32, dirt.len() as i32];
        let mut vertices = top;

        vertices.extend(sides);
        vertices.extend(dirt);

        Mesh { vertices, counts }
    }
}
