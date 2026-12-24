#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Air,
    Grass,
    Water,
}

impl Block {
    pub fn visible_against(self, neighbor: Block) -> bool {
        match self {
            Block::Air => false,
            Block::Grass => neighbor != Block::Grass,
            Block::Water => neighbor == Block::Air,
        }
    }
}
