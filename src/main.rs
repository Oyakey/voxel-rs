//! A simple 3D scene with light shining over a cube sitting on a plane.

mod world;

use bevy::{
    asset::RenderAssetUsages,
    input::mouse::MouseMotion,
    math::ops::floor,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{
        render_resource::{FilterMode, Sampler, SamplerDescriptor},
        texture::DefaultImageSampler,
    },
    window::{CursorGrabMode, CursorOptions},
};

use crate::world::mesh_generator::MeshGenerator;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // .insert_resource(DefaultImageSampler(Sampler {
        //     mag_filter: FilterMode::Nearest,
        //     min_filter: FilterMode::Nearest,
        //     mipmap_filter: FilterMode::Nearest,
        //     ..default()
        // }))
        .add_systems(Startup, setup)
        .add_systems(Update, (move_camera, rotate_camera, grab_mouse))
        .run();
}

fn rotate_camera(
    mut evr_motion: MessageReader<MouseMotion>,
    mut query: Query<&mut Transform, With<Camera3d>>,
) {
    for ev in evr_motion.read() {
        let x_sensitivity = 0.001;
        let y_sensitivity = 0.001;
        let mut transform = query.single_mut().unwrap();
        transform.rotate_y(-ev.delta.x * x_sensitivity);
        // println!("{}", transform.rotation.to_euler(EulerRot::XYZ).0,);
        // if transform.rotation.to_euler(EulerRot::XYZ).0 - ev.delta.y * y_sensitivity < -PI / 2.0 {
        //     return;
        // }
        // if transform.rotation.to_euler(EulerRot::XYZ).0 - ev.delta.y * y_sensitivity > PI / 2.0 {
        //     return;
        // }
        transform.rotate_local_x(-ev.delta.y * y_sensitivity);
    }
}

fn move_camera(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Camera3d>>,
) {
    let mut input_translation = Vec3::new(0.0, 0.0, 0.0);
    if keyboard_input.pressed(KeyCode::KeyW) {
        input_translation.z -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        input_translation.z += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        input_translation.x -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        input_translation.x += 1.0;
    }
    if keyboard_input.pressed(KeyCode::Space) {
        input_translation.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        input_translation.y -= 1.0;
    }

    let delta = time.delta_secs();
    let speed = 5.0;

    let mut transform = query.single_mut().unwrap();

    let rotated_translation =
        input_translation.rotate_y(transform.rotation.to_euler(EulerRot::YXZ).0);

    transform.translation += rotated_translation * delta * speed;
}

/// set up a simple 3D scene
fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // light
    // commands.spawn(SunDisk::EARTH);
    // commands.spawn((
    //     DirectionalLight::default(),
    //     Transform::from_xyz(4.0, 18.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    // ));
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // mesh
    let texture_handle = asset_server.load("images/textures-atlas.png");
    let material = materials.add(
        StandardMaterial {
            // base_color: Color::hsv(32., 360.0, 1.0),
            base_color_texture: Some(texture_handle.clone()),
            // double_sided: true,
            unlit: true,
            ..default()
        }, // Color::hsv(32., 360.0, 1.0),
    );
    for x in 0..3 {
        for y in -4..20 {
            for z in 0..3 {
                commands.spawn((
                    Mesh3d(meshes.add(create_chunk_mesh(x, y, z))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz((x * 16) as f32, (y * 16) as f32, (z * 16) as f32),
                ));
            }
        }
    }
}

fn create_chunk_mesh(chunk_x: i64, chunk_y: i64, chunk_z: i64) -> Mesh {
    let mut generator = MeshGenerator::new([chunk_x, chunk_y, chunk_z]);
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..16 {
                generator.add_block(x, y, z);
            }
        }
    }
    // Create a new mesh using a triangle list topology, where each set of 3 vertices composes a triangle.
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    // Add 4 vertices, each with its own position attribute (coordinate in
    // 3D space), for each of the corners of the parallelogram.
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, generator.positions)
    // Assign a UV coordinate to each vertex.
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, generator.uvs)
    // Assign normals (everything points outwards)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, generator.normals)
    // After defining all the vertices and their attributes, build each triangle using the
    // indices of the vertices that make it up in a counter-clockwise order.
    .with_inserted_indices(Indices::U32(generator.indices))
}

fn grab_mouse(
    mut cursor_options: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    key: Res<ButtonInput<KeyCode>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        cursor_options.visible = false;
        cursor_options.grab_mode = CursorGrabMode::Locked;
    }

    if key.just_pressed(KeyCode::Escape) {
        cursor_options.visible = true;
        cursor_options.grab_mode = CursorGrabMode::None;
    }
}

fn chunk_at_coords(coords: Vec3) -> (f32, f32, f32) {
    return (
        floor(coords.x / 16.),
        floor(coords.y / 16.),
        floor(coords.z / 16.),
    );
}

const RENDER_DISTANCE: i8 = 3;
fn calculate_render_distance(player_coords: Vec3) -> (f32, f32, f32, f32) {
    let chunk = chunk_at_coords(player_coords);
    return (
        chunk.0 - RENDER_DISTANCE as f32,
        chunk.0 + RENDER_DISTANCE as f32,
        chunk.2 - RENDER_DISTANCE as f32,
        chunk.2 + RENDER_DISTANCE as f32,
    );
}
