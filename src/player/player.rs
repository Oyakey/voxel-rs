#[derive(Component)]
pub struct Player {
    pub speed: f32 = 1.0,
}

impl Default for Player {
    fn default() -> Self {
        Self { speed: 1.0 }
    }
}
