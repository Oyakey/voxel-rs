use crate::world::{
    block_type::BlockType,
    facing::{self, Facing},
    get_block_type,
};

pub struct MeshGenerator {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl MeshGenerator {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            uvs: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn add_block(&mut self, x: u8, y: u8, z: u8) {
        let block_type = get_block_type(x, y, z);

        if let BlockType::Air = block_type {
            return;
        }

        let neighbours = get_neighbour_blocks(x, y, z);
        for (block_type, facing) in neighbours {
            if let BlockType::Air = block_type {
                self.add_quad(x, y, z, facing);
            }
        }
    }

    fn add_quad(&mut self, x: u8, y: u8, z: u8, facing: Facing) {
        let last_index: u32 = self.positions.len().try_into().unwrap();

        match facing {
            // Towards negative Y
            Facing::DOWN => {
                self.positions.push([x as f32, y as f32, z as f32]);
                self.positions.push([x as f32, y as f32, z as f32 + 1.0]);
                self.positions
                    .push([x as f32 + 1.0, y as f32, z as f32 + 1.0]);
                self.positions.push([x as f32 + 1.0, y as f32, z as f32]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([0.0, -1.0, 0.0]);
                self.normals.push([0.0, -1.0, 0.0]);
                self.normals.push([0.0, -1.0, 0.0]);
                self.normals.push([0.0, -1.0, 0.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 2);
            }
            // Towards positive Y
            Facing::UP => {
                self.positions.push([x as f32, y as f32 + 1.0, z as f32]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0]);
                self.positions
                    .push([x as f32, y as f32 + 1.0, z as f32 + 1.0]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([0.0, 1.0, 0.0]);
                self.normals.push([0.0, 1.0, 0.0]);
                self.normals.push([0.0, 1.0, 0.0]);
                self.normals.push([0.0, 1.0, 0.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 2);
            }
            // Towards negative Z
            Facing::NORTH => {
                self.positions.push([x as f32 + 1.0, y as f32, z as f32]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32]);
                self.positions.push([x as f32, y as f32 + 1.0, z as f32]);
                self.positions.push([x as f32, y as f32, z as f32]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([0.0, 0.0, -1.0]);
                self.normals.push([0.0, 0.0, -1.0]);
                self.normals.push([0.0, 0.0, -1.0]);
                self.normals.push([0.0, 0.0, -1.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 2);
            }
            // Towards positive Z
            Facing::SOUTH => {
                self.positions.push([x as f32, y as f32, z as f32 + 1.0]);
                self.positions
                    .push([x as f32, y as f32 + 1.0, z as f32 + 1.0]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0]);
                self.positions
                    .push([x as f32 + 1.0, y as f32, z as f32 + 1.0]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([0.0, 0.0, 1.0]);
                self.normals.push([0.0, 0.0, 1.0]);
                self.normals.push([0.0, 0.0, 1.0]);
                self.normals.push([0.0, 0.0, 1.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 3);
                self.indices.push(last_index + 2);
            }
            // Towards negative X
            Facing::WEST => {
                self.positions.push([x as f32, y as f32, z as f32 + 1.0]);
                self.positions
                    .push([x as f32, y as f32 + 1.0, z as f32 + 1.0]);
                self.positions.push([x as f32, y as f32 + 1.0, z as f32]);
                self.positions.push([x as f32, y as f32, z as f32]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([-1.0, 0.0, 0.0]);
                self.normals.push([-1.0, 0.0, 0.0]);
                self.normals.push([-1.0, 0.0, 0.0]);
                self.normals.push([-1.0, 0.0, 0.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 2);
                self.indices.push(last_index + 2);
                self.indices.push(last_index + 3);
                self.indices.push(last_index);
            }
            // Towards positive X
            Facing::EAST => {
                self.positions.push([x as f32 + 1.0, y as f32, z as f32]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32]);
                self.positions
                    .push([x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0]);
                self.positions
                    .push([x as f32 + 1.0, y as f32, z as f32 + 1.0]);

                self.uvs.push([0.0, 1.0]);
                self.uvs.push([0.5, 0.0]);
                self.uvs.push([1.0, 0.0]);
                self.uvs.push([0.5, 1.0]);

                self.normals.push([1.0, 0.0, 0.0]);
                self.normals.push([1.0, 0.0, 0.0]);
                self.normals.push([1.0, 0.0, 0.0]);
                self.normals.push([1.0, 0.0, 0.0]);

                self.indices.push(last_index);
                self.indices.push(last_index + 1);
                self.indices.push(last_index + 2);
                self.indices.push(last_index + 2);
                self.indices.push(last_index + 3);
                self.indices.push(last_index);
            }
        }
    }
}

fn get_neighbour_blocks(x: u8, y: u8, z: u8) -> Vec<(BlockType, facing::Facing)> {
    let mut neighbours = Vec::new();

    if x > 0 {
        neighbours.push((get_block_type(x - 1, y, z), facing::Facing::WEST));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::WEST));
    }
    if x < 15 {
        neighbours.push((get_block_type(x + 1, y, z), facing::Facing::EAST));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::EAST));
    }
    if y > 0 {
        neighbours.push((get_block_type(x, y - 1, z), facing::Facing::DOWN));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::DOWN));
    }
    if y < 15 {
        neighbours.push((get_block_type(x, y + 1, z), facing::Facing::UP));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::UP));
    }
    if z > 0 {
        neighbours.push((get_block_type(x, y, z - 1), facing::Facing::NORTH));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::NORTH));
    }
    if z < 15 {
        neighbours.push((get_block_type(x, y, z + 1), facing::Facing::SOUTH));
    } else {
        neighbours.push((BlockType::Air, facing::Facing::SOUTH));
    }

    return neighbours;
}
