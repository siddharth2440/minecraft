use image::RgbaImage;

pub const TOP: usize = 0;
pub const SIDE: usize = 1;
pub const SOIL: usize = 2;
pub const WATER: usize = 3;

pub const TEXTURE_COUNT: usize = 4;

pub fn load(index: usize) -> RgbaImage {
    let bytes: &[u8] = match index {
        TOP => include_bytes!("../assets/grass_top.jpeg"),
        SIDE => include_bytes!("../assets/grass_side.jpeg"),
        SOIL => include_bytes!("../assets/dirt.jpeg"),
        WATER => include_bytes!("../assets/water.jpeg"),
        _ => unreachable!(),
    };

    image::load_from_memory(bytes).unwrap().into_rgba8()
}
