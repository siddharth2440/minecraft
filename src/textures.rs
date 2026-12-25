use image::RgbaImage;

pub const TOP: usize = 0;
pub const SIDE: usize = 1;
pub const SOIL: usize = 2;
pub const WATER: usize = 3;

pub const BARK: usize = 4;
pub const LOG_END: usize = 5;
pub const LEAVES: usize = 6;

pub const TEXTURE_COUNT: usize = 7;

pub fn load(index: usize) -> RgbaImage {
    let bytes: &[u8] = match index {
        TOP => include_bytes!("../assets/grass_top.jpeg"),
        SIDE => include_bytes!("../assets/grass_side.jpeg"),
        SOIL => include_bytes!("../assets/dirt.jpeg"),
        WATER => include_bytes!("../assets/water.jpeg"),
        BARK => include_bytes!("../assets/snakewood_side.jpeg"),
        LOG_END => include_bytes!("../assets/snakewood_top.jpeg"),
        LEAVES => include_bytes!("../assets/ginkgo_leaves.jpeg"),
        _ => unreachable!(),
    };

    image::load_from_memory(bytes).unwrap().into_rgba8()
}
