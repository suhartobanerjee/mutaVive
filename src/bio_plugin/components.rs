use std::{collections::HashMap, default, time::Duration, usize};
use bevy::{prelude::*, render::render_resource::resource_macros};
use rand::Rng;
use rand_distr::{Beta, BetaError};
use rand::distr::{Distribution, StandardUniform};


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
    pub n_bins: u64,
    //pub genome: HashMap<u64, SvState>,
    pub genome: Vec<u8>,
    pub colour: Vec<f32>,
    pub cell_cycle: CellCycle,
    pub mutation_probability: MutationDistribution,
    pub natural_selection: f32,
    pub mutation_flag: u8
}

impl Default for Cell {
    fn default() -> Self {
        let n_bins: u64 = 10;
        Cell{
            n_bins,
            genome: vec![0; n_bins as usize],
            colour: vec![0.; 3],
            cell_cycle: CellCycle::start(),
            mutation_probability: MutationDistribution::default(),
            natural_selection: 0.8,
            mutation_flag: 0
        }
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
    pub grid: Vec<Cell>
}


