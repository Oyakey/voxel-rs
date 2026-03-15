use bevy::math::ops::sin;

use crate::world::block_type::BlockType;

pub fn get_block_type(x: i64, y: i64, z: i64) -> BlockType {
    let height: f32 = sin(x as f32 / 10.) * 5. + sin(z as f32 / 5.) * 3.;
    if y <= height as i64 {
        BlockType::Solid
    } else {
        BlockType::Hollow
    }
}
