use bevy::{prelude::*, reflect::List, render::render_resource::encase::private::BufferRef};
use rand::Rng;
use rand_distr::{Distribution, StandardUniform};

use super::components::*;


pub fn cycle_cell(mut cell_query: Query<&mut Cell>,
                  time: Res<Time>) {

    for mut cell in cell_query.iter_mut() {
        cell.cell_cycle.cycle_timer.tick(time.delta());

        if cell.cell_cycle.cycle_timer.finished() {
            cell.cell_cycle.next();
            println!("{:?}", cell.cell_cycle.state);
        }
    }
}

pub fn mutate_genomic_region(
    mut commands: Commands,
    mut cell_query: Query<(Entity, &mut Cell), With<Cell>>,
    mut materials: ResMut<Assets<ColorMaterial>>
    ) {

    let mut rng = rand::rng();

    for (entity, mut cell) in cell_query.iter_mut() {
        if cell.cell_cycle.state == CellCycleState::S &&
            cell.mutation_flag == 0 
        {
            let bin: u64 = rng.random_range(0..cell.n_bins);
            let mut_prob: f32 = cell.mutation_probability.dist.unwrap().sample(&mut rng);

            let do_perturb: f32 = rng.random_range(0.0..1.0);
            let mut natural_selection = cell.natural_selection.clone();
            if do_perturb >= 0.9 {
                natural_selection -= rng.random_range(0.0..0.5);
            }

            let mut mutation_success: u8 = 1;
            if mut_prob > natural_selection {
                // mutating only when ref
                mutation_success ^= cell.genome[bin as usize];
                cell.genome[bin as usize] |= 1;
            }
            
            // change colour if mutation was successfull
            if mutation_success == 1 {
                let mut colour_reduce: f32 = 0.0;
                for it in 0..cell.n_bins as usize {
                    colour_reduce += cell.genome[it] as f32;
                }
                colour_reduce /= cell.genome.len() as f32;
                cell.colour
                    .iter_mut()
                    .for_each(|x| *x += colour_reduce as f32);

                commands.entity(entity)
                    .insert(MeshMaterial2d(materials.add(Color::srgb(cell.colour[0], cell.colour[1], cell.colour[2]))));

                cell.mutation_flag = 1;
            }

        }
    }
}

pub fn g1_update(mut cell_query: Query<&mut Cell, With<Cell>>) {
    for mut cell in cell_query.iter_mut() {
        if cell.cell_cycle.state == CellCycleState::G1 {
            cell.mutation_flag = 0;
        }
    }
}

pub fn check_neighbour(cell_query: Query<&Cell>) {
    for cell in cell_query.get_single() {

    }
}




/*
pub fn kill_cell(mut commands: Commands,
                 mut cell_query: Query<(Entity, &mut Cell), With<Cell>>) {

    for (entity, mut cell) in cell_query.iter_mut() {
        let mut ref_flag = false;
        for pos in cell.genome.iter() {
            match pos {
                SvState::Ref => {
                    ref_flag = true;
                    break;
                },
                _ => {}
            }
        }

        if !ref_flag {
            commands.entity(entity)
                .remove::<Cell>();
        }
    }
}
*/
