use bevy::prelude::*;

pub mod bioplugin;
use bioplugin::BioPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BioPlugin)
        //.add_systems(Startup, (setup_camera, spawn_cells))
        .run();
}
