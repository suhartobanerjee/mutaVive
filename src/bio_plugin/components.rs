use std::{collections::HashMap, default, time::Duration, usize};
use bevy::{prelude::*, reflect::List};
use rand::{rng, Rng};
use rand_distr::{Beta, BetaError};
use rand::distr::{Distribution, StandardUniform};

const ENV_BOUNDARIES: (f32, f32, f32, f32) = (-500., 500., -300., 300.);

#[derive(Debug, Clone, Copy)]
pub enum SvState {
    Ref,
    Amp,
    Del,
    Inv,
}

impl Distribution<SvState> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> SvState {
        let idx: u8 = rng.random_range(0..3);
        match idx {
            0 => SvState::Amp,
            1 => SvState::Del,
            2 => SvState::Inv,
            _ => SvState::Ref,
        }
    }
}

#[derive(Debug, Default, Eq, PartialEq, Hash, PartialOrd, Ord, Clone)]
pub enum CellCycleState {
    #[default]
    G1,
    S,
    G2
}


#[derive(Component, Debug, PartialEq, Eq, Clone)]
pub struct CellCycle {
    pub state: CellCycleState,
    pub timespan: u64,
    pub cycle_timer: Timer,
    pub cycle_timespans: HashMap<CellCycleState, u64>,
}

impl CellCycle {
    pub fn start() -> Self {
        let mut cycle_timespans: HashMap<CellCycleState, u64> = HashMap::new();
        cycle_timespans.insert(CellCycleState::G1, 5);
        cycle_timespans.insert(CellCycleState::S, 3);
        cycle_timespans.insert(CellCycleState::G2, 2);

        let timespan = *cycle_timespans.get(&CellCycleState::G1).unwrap();

        CellCycle {
            state: CellCycleState::G1,
            cycle_timer: Timer::new(Duration::from_secs(timespan), TimerMode::Once),
            timespan,
            cycle_timespans

        }
    }

    pub fn next(&mut self) {
        self.state = match self.state {
            CellCycleState::G1 => CellCycleState::S,
            CellCycleState::S => CellCycleState::G2,
            CellCycleState::G2 => CellCycleState::G1
        };
        self.timespan = *self.cycle_timespans.get(&self.state).unwrap();
        self.cycle_timer = Timer::new(Duration::from_secs(self.timespan), TimerMode::Once);
    }
}

#[derive(Debug, Clone)]
pub struct MutationDistribution {
    pub alpha: f32,
    pub beta: f32,
    pub dist: Result<Beta<f32>, BetaError>
}

impl Default for MutationDistribution {
    fn default() -> Self {
        let alpha = 1.;
        let beta = 5.;
        MutationDistribution {
            alpha,
            beta,
            dist: Beta::new(alpha, beta)
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Cell {
    pub genome: Vec<u8>,
    pub genome_size: u64,
    pub colour: Vec<f32>,
    pub starting_coords: Vec3,
    pub cell_cycle: CellCycle,
    pub mutation_probability: MutationDistribution,
    pub natural_selection: f32,
    pub mutation_flag: u8,
    pub replication_flag: u8,
    pub velocity: f32,
    pub angle: f32,
    pub direction: Vec3,
    pub random_walk: bool,
    pub energy: f32
}

impl Default for Cell {
    fn default() -> Self {
        let n_bins: u64 = 10;
        let mut rng = rng();
        let angle: f32 = rng.random_range(0.0..std::f32::consts::TAU);

        let mut colour: Vec<f32> = Vec::with_capacity(3);
        for _ in 0..3 {
            colour.push(rng.random_range(0.0..1.0));
        }

        let mut starting_coords = Vec3::new(
            rng.random_range(ENV_BOUNDARIES.0..ENV_BOUNDARIES.1),
            rng.random_range(ENV_BOUNDARIES.2..ENV_BOUNDARIES.3),
            1.0
        );

        Cell{
            genome: vec![0; n_bins as usize],
            genome_size: n_bins,
            colour,
            starting_coords,
            cell_cycle: CellCycle::start(),
            mutation_probability: MutationDistribution::default(),
            natural_selection: 0.8,
            mutation_flag: 0,
            replication_flag: 0,
            velocity: 90.,
            angle: angle,
            direction: Vec3::new(angle.cos(), angle.sin(), 0.0),
            random_walk: true,
            energy: 1.0
        }
    }
}

impl Cell {
    pub fn divide(&self) -> Self {
        let mut daughter_cell = Cell::default();
        daughter_cell.replication_flag = 1;

        return daughter_cell;
    }
}

pub struct Brain {
    pub memory_size: usize,
    pub memory: Vec<u8>
}

impl Brain {
    fn new() -> Self { 
        let size: usize = 1;
        Brain { 
            memory_size: size,
            memory: Vec::with_capacity(size)
        }
    }

    fn push(&mut self, item: u8) {
        self.memory[0] = item;
    }
}

#[derive(Resource)]
pub struct Perturbation {
    pub reduction: f32,
    pub duration: u64,
    pub timer: Timer,
}

impl Default for Perturbation {
    fn default() -> Self {
        let duration = 2;
        Perturbation { 
            reduction: 0.,
            duration,
            timer: Timer::new(Duration::from_secs(duration), TimerMode::Once),
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Tissue {
    pub grid: Vec<Cell>,
    pub dimensions: (u64, u64),
    pub neighbours: Vec<Vec<Option<u64>>>
}

impl Tissue {
    fn set_neighbours(&mut self) {
        for it in 0..self.dimensions.0 * self.dimensions.1 {
            let mut neighbours: Vec<Option<u64>> = vec![None; 6];

            // left
            if it.rem_euclid(self.dimensions.1) > 0 {
                neighbours[0] = Some(it - 1);
            }

            // left top
            if it > self.dimensions.1 && it.rem_euclid(self.dimensions.1) > 0 {
                neighbours[1] = Some(it - self.dimensions.1 - 1);
            }

            // right top
            if it > self.dimensions.1 && it.rem_euclid(self.dimensions.1) + 1 < self.dimensions.1 {
                neighbours[2] = Some(it - self.dimensions.1);
            }

            // right
            if it.rem_euclid(self.dimensions.1) + 1 < self.dimensions.1 {
                neighbours[3] = Some(it + 1);
            }

            // right bottom
            if it.div_euclid(self.dimensions.1) < self.dimensions.0 && it.rem_euclid(self.dimensions.1) + 1 < self.dimensions.1 {
                neighbours[4] = Some(it + self.dimensions.1);
            }

            // left bottom
            if it.div_euclid(self.dimensions.1) < self.dimensions.0 && it.rem_euclid(self.dimensions.1) > 0 {
                neighbours[5] = Some(it + self.dimensions.1 - 1)
            }

            self.neighbours.push(neighbours);
        }
    }

    pub fn new(dimensions: (u64, u64)) -> Self {
        let mut tissue = Tissue {
            dimensions,
            grid: Vec::with_capacity((dimensions.0 * dimensions.1) as usize),
            neighbours: Vec::with_capacity((dimensions.0 * dimensions.1) as usize),
        };

        tissue.set_neighbours();

        return tissue;
    }
}

#[derive(Component)]
pub struct Food;

#[derive(Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum WorldState {
    #[default]
    DAY,
    NIGHT
}

#[derive(Resource)]
pub struct WorldClock {
    pub dayspan: u64,
    pub nightspan: u64,
    pub clock: Timer,
    pub world_state: WorldState,
    pub generation: u64
}

impl Default for WorldClock {
    fn default() -> Self {
        let dayspan = 10;
        WorldClock { 
            dayspan,
            nightspan: 5,
            clock: Timer::new(Duration::from_secs(dayspan), TimerMode::Once),
            world_state: WorldState::DAY,
            generation: 1
        }
    }
}

#[derive(Component)]
pub struct GenText;
