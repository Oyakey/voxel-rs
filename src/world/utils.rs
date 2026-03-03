use crate::world::block_type::BlockType;

pub fn get_block_type(x: u8, y: u8, z: u8) -> BlockType {
    if (y + x + z) < 9 {
        BlockType::Solid
    } else {
        BlockType::Hollow
    }
}
