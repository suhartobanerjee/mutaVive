use bevy::prelude::*;
use rand::Rng;
use rand_distr::{Distribution, StandardUniform};

use super::components::{Cell, CellCycleState};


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


pub fn mutate_genomic_region(mut cell_query: Query<&mut Cell, With<Cell>>) {

    let mut rng = rand::rng();

    for mut cell in cell_query.iter_mut() {
        if cell.cell_cycle.state == CellCycleState::S {
            let bin: u64 = rng.random_range(0..cell.n_bins);
            let mut_prob: f32 = cell.mutation_probability.dist.unwrap().sample(&mut rng);

            if mut_prob > cell.natural_selection {
                // println!("bin: {}, llr: {}", bin, mut_prob);

                cell.genome
                    .entry(bin)
                    .or_insert(rng.sample(StandardUniform));
            }
        }

    }
}


// to modify after wards
/*
pub fn modulate_selection_pressure(mut cell_query: Query<&mut Cell>) {
    for mut cell in cell_query.iter_mut(){
        match cell.cell_cycle.state {
            CellCycleState::G2 => {
                let mut_bases: f32 = cell.genome.iter().map(|&gen| match gen {
                    SvState::Ref => 0.,
                    _ => 1.
                }).sum();

                let mut_prop = mut_bases / cell.n_bases as f32;

                if mut_prop > 0. {
                    cell.natural_selection -= NATURAL_SELECTION_STEP * mut_prop;
                }

            },
            _ => continue
        };
    }
}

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
