use bevy::prelude::*;
use rand::{rng, Rng};
use rand_distr::Distribution;
use std::{f32::consts::{PI, TAU}, time::Duration};

use super::components::*;

const CAP_RADIUS: f32 = 15.;
const CAP_HHEIGHT: f32 = 20.;
const CAP_COLOUR: (f32, f32, f32) = (0.98, 0.8, 0.77);
const GRASS_COLOUR: (f32, f32, f32) = (0.255, 0.596, 0.039);
// const TREE_COLOUR: (f32, f32, f32) = (0., 0.49, 0.);
const FOOD_COLOUR: (f32, f32, f32) = (0.988, 0.663, 0.012);
const FOOD_SIZE: f32 = 10.;
const ENV_DIMS: (f32, f32) = (1200., 700.);
const ENV_BOUNDARIES: (f32, f32, f32, f32) = (-500., 500., -300., 300.);
const MOVE_COST: f32 = 1e-3;
const REPLICATION_ENERGY_THRESHOLD: f32 = 1.0;
const GENERATION: u64 = 1;


pub fn setup_camera(mut commands: Commands) {
    commands.spawn(
        Camera2d::default(),
    );
}

pub fn spawn_cells(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>) {

    for _ in 0..10 {
        let cell = Cell::default();
        commands.spawn((
                Mesh2d(meshes.add(Capsule2d::new(CAP_RADIUS, CAP_HHEIGHT))),
                MeshMaterial2d(materials.add(Color::srgb(cell.colour[0], cell.colour[1], cell.colour[2]))),
                Transform {
                    translation: cell.starting_coords,
                    ..default()
                },
                cell,
        ));
    }
}

pub fn spawn_environment(
    mut commands: Commands,
    world_clock: Res<WorldClock>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>) {

    commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(ENV_DIMS.0, ENV_DIMS.1))),
            MeshMaterial2d(materials.add(Color::srgb(GRASS_COLOUR.0, GRASS_COLOUR.1, GRASS_COLOUR.2)))
            ));
    commands.spawn((
            Text::new(format!("Generation: {}, {:?}", world_clock.generation, world_clock.world_state)),
            GenText
    ));

    // generating food randomly on the grass area
    let mut rng = rand::rng();
    for _ in 0..10 {
        let x_coord = rng.random_range(ENV_BOUNDARIES.0..ENV_BOUNDARIES.1);
        let y_coord = rng.random_range(ENV_BOUNDARIES.2..ENV_BOUNDARIES.3);
        commands.spawn((
                Mesh2d(meshes.add(Circle::new(FOOD_SIZE))),
                MeshMaterial2d(materials.add(Color::srgb(FOOD_COLOUR.0, FOOD_COLOUR.1, FOOD_COLOUR.2))),
                Food,
                Transform {
                    translation: Vec3 { x: x_coord, y: y_coord, z: 1. },
                    ..default()
                }
        ));

    }
}

pub fn move_cell(
    mut cell_query: Query<(&mut Transform, &mut Cell)>,
    world_clock: Res<WorldClock>,
    time: Res<Time>,
    ) {
    if world_clock.world_state == WorldState::DAY {
        let mut rng = rng();
        for (mut transform, mut cell) in cell_query.iter_mut() {
            if cell.random_walk {
                let change_decision: bool = rng.random_bool(0.03);

                if change_decision {
                    cell.angle = rng.random_range(0.0..TAU);
                    cell.direction = Vec3{
                        x: cell.angle.cos(),
                        y: cell.angle.sin(),
                        z: 0.0
                    }
                } 
            }
            let mut translate = transform.translation + cell.direction * cell.velocity * time.delta_secs();

            // checking boundaries
            let hit_left = translate.x < ENV_BOUNDARIES.0;
            let hit_right = translate.x > ENV_BOUNDARIES.1;
            let hit_bottom = translate.y < ENV_BOUNDARIES.2;
            let hit_top = translate.y > ENV_BOUNDARIES.3;

            // Bounce horizontally
            if hit_left || hit_right {
                cell.angle += PI;
                if cell.angle > TAU {
                    cell.angle -= TAU;
                }
                cell.direction = Vec3{
                    x: cell.angle.cos(),
                    y: cell.angle.sin(),
                    z: 0.0
                };
                translate = transform.translation + cell.direction * cell.velocity * time.delta_secs();
            }

            // Bounce vertically
            if hit_bottom || hit_top {
                cell.angle += PI;
                if cell.angle > TAU {
                    cell.angle -= TAU;
                }
                cell.direction = Vec3{
                    x: cell.angle.cos(),
                    y: cell.angle.sin(),
                    z: 0.0
                };
                translate = transform.translation + cell.direction * cell.velocity * time.delta_secs();
            }

            // updating the translation after bounds check
            transform.translation = translate;

            // cost of walking
            cell.energy -= MOVE_COST;
        }
    }
}

pub fn eat_food(
    mut cell_query: Query<(&Transform, &mut Cell), With<Cell>>,
    food_query: Query<(&Transform, Entity), With<Food>>,
    mut commands: Commands,
    ) {

    for (cell_transform, mut cell) in cell_query.iter_mut() {
        for (food_transform, food_entity) in food_query.iter() {
            let distance = food_transform.translation.distance(cell_transform.translation) 
                - FOOD_SIZE - CAP_RADIUS;

            if distance < 1.0 {
                cell.energy += 1.0;
                commands.entity(food_entity).despawn();
            }

        }
    }
}

pub fn cycle_cell(mut cell_query: Query<&mut Cell>,
                  time: Res<Time>) {

    for mut cell in cell_query.iter_mut() {
        cell.cell_cycle.cycle_timer.tick(time.delta());

        if cell.cell_cycle.cycle_timer.finished() {
            cell.cell_cycle.next();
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
            let bin: u64 = rng.random_range(0..cell.genome_size);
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
                for it in 0..cell.genome_size as usize {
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

pub fn kill_cell(mut commands: Commands,
                 cell_query: Query<(Entity, &Cell), With<Cell>>) {

    for (entity, cell) in cell_query.iter() {
        if cell.energy <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn replication(
    mut commands: Commands,
    world_clock: Res<WorldClock>,
    mut cell_query: Query<&mut Cell, With<Cell>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>
    ) {
    match world_clock.world_state {
        WorldState::NIGHT => {
            for mut cell in cell_query.iter_mut() {
                if cell.energy >= REPLICATION_ENERGY_THRESHOLD && cell.replication_flag == 0 {
                    cell.replication_flag = 1;
                    let daughter_cell = cell.divide();
                    commands.spawn((
                            Mesh2d(meshes.add(Capsule2d::new(CAP_RADIUS, CAP_HHEIGHT))),
                            MeshMaterial2d(materials.add(Color::srgb(daughter_cell.colour[0], daughter_cell.colour[1], daughter_cell.colour[2]))),
                            Transform {
                                translation: daughter_cell.starting_coords,
                                ..default()
                            },
                            daughter_cell,
                    ));
                }
            }
        },
        WorldState::DAY => {
            for mut cell in cell_query.iter_mut() {
                if cell.replication_flag == 1 {
                    cell.replication_flag = 0;
                }
            }
        }
    }
}

pub fn regulate_world_state(
    mut commands: Commands,
    mut world_clock: ResMut<WorldClock>,
    mut gen_text: Query<(Entity, &mut GenText)>,
    time: Res<Time>
    ) {
    if world_clock.clock.tick(time.delta()).just_finished() {
        match world_clock.world_state {
            WorldState::DAY => {
                world_clock.clock = Timer::new(Duration::from_secs(world_clock.nightspan), TimerMode::Once);
                world_clock.world_state = WorldState::NIGHT;
                let (text_id, _) = gen_text.get_single_mut().unwrap();
                commands.entity(text_id)
                    .remove::<Text>()
                    .insert(Text::new(format!("Generation: {}, {:?}", world_clock.generation, world_clock.world_state)));
                world_clock.generation += 1;
            },
            WorldState::NIGHT => {
                world_clock.clock = Timer::new(Duration::from_secs(world_clock.dayspan), TimerMode::Once);
                world_clock.world_state = WorldState::DAY;
                let (text_id, _) = gen_text.get_single_mut().unwrap();
                commands.entity(text_id)
                    .remove::<Text>()
                    .insert(Text::new(format!("Generation: {}, {:?}", world_clock.generation, world_clock.world_state)));
            }
        }

    }
}
