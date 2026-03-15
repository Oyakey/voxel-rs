use crate::world::{
    block_type::BlockType,
    facing::{self, Facing},
    get_block_type,
};

const ATLAS_SIZE: (f32, f32) = (128., 64.);
const DIRT_TILE: (f32, f32) = (7., 40.);

pub struct MeshGenerator {
    pub coords: [i64; 3],
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl MeshGenerator {
    pub fn new(coords: [i64; 3]) -> Self {
        Self {
            coords: coords,
            positions: Vec::new(),
            uvs: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn add_block(&mut self, x: u8, y: u8, z: u8) {
        let block_type = get_block_type(
            self.coords[0] * 16 + x as i64,
            self.coords[1] * 16 + y as i64,
            self.coords[2] * 16 + z as i64,
        );

        if let BlockType::Hollow = block_type {
            return;
        }

        let neighbours = get_neighbour_blocks(
            self.coords[0] * 16 + x as i64,
            self.coords[1] * 16 + y as i64,
            self.coords[2] * 16 + z as i64,
        );
        for (block_type, facing) in neighbours {
            if let BlockType::Hollow = block_type {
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

                self.get_uvs_from_atlas(DIRT_TILE, ATLAS_SIZE);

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

                self.get_uvs_from_atlas(DIRT_TILE, ATLAS_SIZE);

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

                self.get_uvs_from_atlas(DIRT_TILE, ATLAS_SIZE);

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

                self.get_uvs_from_atlas(DIRT_TILE, ATLAS_SIZE);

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

                self.get_uvs_from_atlas(DIRT_TILE, ATLAS_SIZE);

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

                self.get_uvs_from_atlas((7., 40.), ATLAS_SIZE);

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

    fn get_uvs_from_atlas(&mut self, tile_coords: (f32, f32), tiles_in_atlas: (f32, f32)) {
        let tile_width = 1. / tiles_in_atlas.0;
        let tile_height = 1. / tiles_in_atlas.1;
        let offset_x = tile_coords.0 * tile_width;
        let offset_y = tile_coords.1 * tile_height;

        self.uvs.push([offset_x, offset_y + tile_height]); // Bottom-left
        self.uvs
            .push([offset_x + tile_width, offset_y + tile_height]); // Bottom-right
        self.uvs.push([offset_x + tile_width, offset_y]); // Top-right
        self.uvs.push([offset_x, offset_y]); // Top-left
    }
}

fn get_neighbour_blocks(x: i64, y: i64, z: i64) -> Vec<(BlockType, facing::Facing)> {
    let mut neighbours = Vec::new();

    // if x > 0 {
    neighbours.push((get_block_type(x as i64 - 1, y, z), facing::Facing::WEST));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::WEST));
    // }
    // if x < 15 {
    neighbours.push((get_block_type(x as i64 + 1, y, z), facing::Facing::EAST));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::EAST));
    // }
    // if y > 0 {
    neighbours.push((get_block_type(x, y as i64 - 1, z), facing::Facing::DOWN));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::DOWN));
    // }
    // if y < 15 {
    neighbours.push((get_block_type(x, y as i64 + 1, z), facing::Facing::UP));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::UP));
    // }
    // if z > 0 {
    neighbours.push((get_block_type(x, y, z as i64 - 1), facing::Facing::NORTH));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::NORTH));
    // }
    // if z < 15 {
    neighbours.push((get_block_type(x, y, z as i64 + 1), facing::Facing::SOUTH));
    // } else {
    //     neighbours.push((BlockType::Hollow, facing::Facing::SOUTH));
    // }

    return neighbours;
}
