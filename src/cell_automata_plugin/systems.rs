use bevy::prelude::*;
use crate::bio_plugin::components::*;

//const LOWER_Y: f32 = -340.0;
//const FIRST_X: f32 = -620.0;
const CAMERA_VP_HEIGHT: f32 = 20.;
const CAMERA_SCALE: f32 = 0.01;
const GRID: (u32, u32) = (40, 40);
const CELL_SIZE: f32 = 10.0;
const X_OFFSET: f32 = 2. * CELL_SIZE;
const ODD_OFFSET: f32 = CELL_SIZE;
const Y_OFFSET: f32 = 1.7 * CELL_SIZE;


pub fn setup_camera(mut commands: Commands) {
    // let map_center = (GRID.0 as f32 / 2.0, GRID.1 as f32 / 2.0);
    // let map_center = (30., 20.);
    commands.spawn(
        Camera2d::default(),
    );
}

pub fn spawn_cells(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    window_query: Query<&Window>,
    mut materials: ResMut<Assets<ColorMaterial>>) {

    let window = window_query.get_single().unwrap();

    // let mut coord_x = 1.;
    let mut pos_x: f32 = 0.;
    let mut pos_y: f32 = 0.;
    let mut tissue = Tissue { grid: Vec::with_capacity((GRID.0 * GRID.1) as usize)};
    for it1 in 0..GRID.0 * GRID.1 {
        pos_x = it1.rem_euclid(GRID.1) as f32;
        pos_y = it1.div_euclid(GRID.1) as f32;

        if pos_y.rem_euclid(2.) == 1. {
            // coord_x = (FIRST_X + X_OFFSET * pos_x as f32) + ODD_OFFSET;
            pos_x = X_OFFSET * pos_x + ODD_OFFSET - (window.width() as f32 * 0.5);
        } else {
            // coord_x = FIRST_X + X_OFFSET * pos_x as f32;
            pos_x = X_OFFSET * pos_x - (window.width() as f32 * 0.5);
        }
        pos_y = Y_OFFSET * pos_y - (window.height() * 0.5);

        let cell = Cell::default();
        let cell_colour = (cell.colour[0], cell.colour[1], cell.colour[2]);
        tissue.grid.push(cell);
        commands.spawn((
                Mesh2d(meshes.add(RegularPolygon::new(CELL_SIZE, 6))),
                MeshMaterial2d(materials.add(Color::srgb(cell_colour.0, cell_colour.1, cell_colour.2))),
                tissue.grid[it1 as usize].clone(),
                Transform {
                    //translation: Vec3::new(coord_x, LOWER_Y + Y_OFFSET * pos_y as f32, 0.),
                    translation: Vec3::new(pos_x, pos_y, 0.),
                    ..default() 
                }
        ));
    }
}
