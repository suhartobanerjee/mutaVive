use bevy::prelude::*;

pub mod bio_plugin;
use bio_plugin::BioPlugin;

// pub mod sim_display_plugin;
// use sim_display_plugin::SimDisplayPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BioPlugin)
        // .add_plugins(SimDisplayPlugin)
        //.add_systems(Startup, (setup_camera, spawn_cells))
        .run();
}
