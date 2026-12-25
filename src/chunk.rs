use core::f64;
use noise::{NoiseFn, Perlin};

use crate::{
    block::Block,
    textures::{self, TEXTURE_COUNT},
    vertex::VERTICES,
};

pub struct Mesh {
    pub vertices: Vec<MeshVertex>,
    pub counts: [i32; 7],
}

/*
    X   16
    Y   16
    Z   17

    Chunk:   16 * 16 * 16
*/
pub const SIDE: usize = 32;
const WATERLEVEL: usize = 4;

const SCALE: f64 = 15.0;
const BASE: f64 = 8.0;
const AMPLITUDE: f64 = 6.0;

pub type MeshVertex = [f32; 8];

fn height(perlin_noise: &Perlin, x: i64, z: i64) -> usize {
    let (x, z) = (x as f64, z as f64);
    let k = f64::consts::FRAC_1_SQRT_2 / SCALE;
    let value = perlin_noise.get([(x - z) * k, (x + z) * k]);
    (BASE + AMPLITUDE * value).round().clamp(1.0, SIDE as f64) as usize
}

pub struct Chunk {
    blocks: [[[Block; SIDE]; SIDE]; SIDE],
}

impl Chunk {
    pub fn generate(noise: &Perlin, [cx, cz]: [i64; 2]) -> Chunk {
        let mut chunk = Self::empty();
        let mut tree = None;
        let mut best = 0.35;

        for z in 0..SIDE {
            for x in 0..SIDE {
                // random heights
                let h = height(
                    &noise,
                    cx * SIDE as i64 + x as i64, // world_x = chunk_x * 16 + local_x;
                    cz * SIDE as i64 + z as i64, // world_z = chunk_z * 16 + local_z;
                );
                for y in 0..h {
                    chunk.blocks[y][z][x] = Block::Grass;
                }

                for y in 0..WATERLEVEL {
                    chunk.blocks[y][z][x] = Block::Water;
                }

                if h > WATERLEVEL
                    && h + 6 < SIDE
                    && (2..SIDE - 2).contains(&x)
                    && (2..SIDE - 2).contains(&z)
                {
                    let score = noise.get([
                        (cx as f64 * SIDE as f64 + x as f64) * 0.47 + 100., // world_x = chunk_x * 16 + local_x;
                        (cz as f64 * SIDE as f64 + z as f64) * 0.47 + 100., // world_z = chunk_z * 16 + local_z;
                    ]);

                    if score > best {
                        best = score;
                        tree = Some((x, h, z))
                    }
                }
            }
        }

        if let Some((x, h, z)) = tree {
            chunk.generate_tree(x, h, z);
        }

        chunk
    }

    fn generate_tree(&mut self, x: usize, h: usize, z: usize) {
        for y in h..h + 4 {
            self.blocks[y][z][x] = Block::Wood;
        }

        for y in h + 4..=h + 6 {
            let radius = if y == h + 6 { 1 } else { 2 };
            for lz in z - radius..=z + radius {
                for lx in x - radius..=x + radius {
                    if self.blocks[y][lz][lx] == Block::Air {
                        self.blocks[y][lz][lx] = Block::Leaves;
                    }
                }
            }
        }
    }

    pub fn empty() -> Self {
        Self {
            blocks: [[[Block::Air; SIDE]; SIDE]; SIDE],
        }
    }

    pub fn block(&self, x: i32, y: i32, z: i32) -> Block {
        let inside = 0..SIDE as i32;
        if !inside.contains(&x) || !inside.contains(&y) || !inside.contains(&z) {
            return Block::Air;
        }
        self.blocks[y as usize][z as usize][x as usize]
    }

    pub fn mesh_with_neighbors<F>(&self, outside: F) -> Mesh
    where
        F: Fn(i32, i32, i32) -> Block,
    {
        let mut groups: [Vec<MeshVertex>; TEXTURE_COUNT] = std::array::from_fn(|_| Vec::new());

        let directions: [(i32, i32, i32); 6] = [
            (0, 1, 0),  // Top
            (0, 0, 1),  // Front
            (0, 0, -1), // Back
            (1, 0, 0),  // Right
            (-1, 0, 0), // Left
            (0, -1, 0), // Bottom
        ];

        for y in 0..SIDE as i32 {
            for z in 0..SIDE as i32 {
                for x in 0..SIDE as i32 {
                    let block = self.block(x, y, z);
                    if block == Block::Air {
                        continue;
                    }

                    for (face, (dx, dy, dz)) in directions.into_iter().enumerate() {
                        let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                        let inside = 0..SIDE as i32;

                        let neighbor = if inside.contains(&nx) && inside.contains(&nz) {
                            self.block(nx, ny, nz)
                        } else {
                            outside(nx, ny, nz)
                        };

                        if !block.visible_against(neighbor) {
                            continue;
                        }

                        let texture: usize = match block {
                            Block::Water => textures::WATER,
                            Block::Wood if face == 0 || face == 5 => textures::LOG_END,
                            Block::Wood => textures::BARK,
                            Block::Leaves => textures::LEAVES,
                            Block::Grass if face == 0 => textures::TOP,
                            Block::Grass
                                if face == 5 || self.block(x, y + 1, z) == Block::Grass =>
                            {
                                textures::SOIL
                            }
                            Block::Grass => textures::SIDE,
                            Block::Air => continue,
                        };

                        let group = &mut groups[texture];
                        let first = face * 6;

                        for &[vx, vy, vz, u, v] in &VERTICES[first..first + 6] {
                            group.push([
                                vx + x as f32,
                                vy + y as f32,
                                vz + z as f32,
                                u,
                                v,
                                dx as f32,
                                dy as f32,
                                dz as f32,
                            ]);
                        }
                    }
                }
            }
        }

        let counts = std::array::from_fn(|i| groups[i].len() as i32);
        let vertices = groups.into_iter().flatten().collect();

        Mesh { vertices, counts }
    }
}
