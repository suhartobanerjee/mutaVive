use bevy::prelude::*;

//pub mod components;
pub mod systems;

use systems::{setup_camera, spawn_cells};

pub struct CellAutomataPlugin;

impl Plugin for CellAutomataPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, spawn_cells));
    }
}
