#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Air,
    Grass,
    Water,
    Wood,
    Leaves,
}

impl Block {
    pub fn visible_against(self, neighbor: Block) -> bool {
        match self {
            Block::Air => false,
            Block::Grass | Block::Wood => {
                matches!(neighbor, Block::Air | Block::Water)
            }
            Block::Leaves => matches!(neighbor, Block::Air | Block::Water),
            Block::Water => neighbor == Block::Air,
        }
    }
}
