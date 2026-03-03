//! A simple 3D scene with light shining over a cube sitting on a plane.

mod world;

use bevy::{
    asset::RenderAssetUsages,
    input::mouse::MouseMotion,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::world::mesh_generator::MeshGenerator;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (move_camera, rotate_camera, grab_mouse))
        .run();
}

fn rotate_camera(
    mut evr_motion: MessageReader<MouseMotion>,
    mut query: Query<&mut Transform, With<Camera3d>>,
) {
    for ev in evr_motion.read() {
        let mut transform = query.single_mut().unwrap();
        transform.rotate_y(-ev.delta.x / 1000.0);
        transform.rotate_local_x(-ev.delta.y / 1000.0);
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
    let speed = 2.0;

    let mut transform = query.single_mut().unwrap();

    let rotated_translation =
        input_translation.rotate_y(transform.rotation.to_euler(EulerRot::YXZ).0);

    transform.translation += rotated_translation * delta * speed;
}

/// set up a simple 3D scene
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 18.0, 4.0),
    ));
    // camera
    commands.spawn((Camera3d::default(), Transform::from_xyz(-2.5, 4.5, 9.0)));
    commands.spawn((
        Mesh3d(meshes.add(create_chunk_mesh())),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn create_chunk_mesh() -> Mesh {
    let mut generator = MeshGenerator::new();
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
