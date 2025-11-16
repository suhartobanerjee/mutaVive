use bevy::prelude::*;

pub mod systems;
pub mod components;
use systems::*;
use components::*;

pub struct BioPlugin;

impl Plugin for BioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldClock>()
            .add_systems(Startup, (setup_camera, spawn_cells, spawn_environment))
            .add_systems(PreUpdate, regulate_world_state)
            .add_systems(Update, (move_cell, eat_food, replication, kill_cell));
    }
}
