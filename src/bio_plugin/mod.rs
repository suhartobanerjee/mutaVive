use bevy::prelude::*;

pub mod systems;
pub mod components;
use systems::{cycle_cell, mutate_genomic_region, g1_update};


pub struct BioPlugin;

impl Plugin for BioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (cycle_cell, mutate_genomic_region, g1_update));
        
    }
    
}
