use std::collections::HashMap;

use noise::Perlin;

use crate::chunk::{Chunk, Mesh, SIDE};

pub type Key = [i64; 2];
pub const PERLIN_SEED: u32 = 42;
pub const RADIUS: i64 = 3;

pub struct World {
    pub center: Key,
    noise: Perlin,
    chunks: HashMap<Key, Chunk>,
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            center: [0, 0],
            noise: Perlin::new(PERLIN_SEED),
            chunks: HashMap::new(),
        };
        world.load([0, 0]);
        world
    }

    fn load(&mut self, center: Key) {
        self.center = center;
        let [cx, cz] = center;

        let r = RADIUS + 1;

        self.chunks
            .retain(|&[x, z], _| (x - cx).abs() <= r && (z - cz).abs() <= r);

        for x in cx - r..=cx + r {
            for z in cz - r..=cz + r {
                let key = [x, z];
                self.chunks
                    .entry(key)
                    .or_insert_with(|| Chunk::generate(&self.noise, key));
            }
        }
    }

    pub fn follow(&mut self, eye: &mut glm::Vec3) {
        let size = SIDE as f32;

        let dx = (eye.x / size).floor() as i64;
        let dz = (eye.z / size).floor() as i64;

        if dx == 0 && dz == 0 {
            return;
        }

        eye.x -= dx as f32 * size;
        eye.z -= dz as f32 * size;

        self.load([self.center[0] + dx, self.center[1] + dz]);
    }

    fn solid_from(&self, key: Key, x: i32, y: i32, z: i32) -> bool {
        let size = SIDE as i32;
        if !(0..size).contains(&y) {
            return false;
        }

        let offset_x = x.div_euclid(size);
        let offset_z = z.div_euclid(size);
        let chunk_x = key[0] + offset_x as i64;
        let chunk_z = key[1] + offset_z as i64;

        let local_x = x.rem_euclid(size);
        let local_z = z.rem_euclid(size);

        self.chunks[&[chunk_x, chunk_z]].solid_block_exists(local_x, y, local_z)

        // let neighbor_key = [chunk_x, chunk_z];
        // match self.chunks.get(&neighbor_key) {
        //     Some(chunk) => chunk.solid_block_exists(local_x, y, local_z),

        //     None => false,
        // }
    }

    pub fn mesh(&self, key: Key) -> Mesh {
        let chunk = &self.chunks[&key];

        let check_neighbor = |x, y, z| self.solid_from(key, x, y, z);
        chunk.mesh_with_neighbors(check_neighbor)
    }
}
