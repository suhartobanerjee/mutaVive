use bevy::prelude::*;

pub mod bio_plugin;
use bio_plugin::BioPlugin;

pub mod cell_automata_plugin;
use cell_automata_plugin::CellAutomataPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(BioPlugin)
        .add_plugins(CellAutomataPlugin)
        //.add_systems(Startup, (setup_camera, spawn_cells))
        .run();
}
