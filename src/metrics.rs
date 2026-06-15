use std::fmt;

use crate::analysis::AnalysisFlags;

pub type MetricsPermutations = [LevelMetricsSet; AnalysisFlags::N_PERMUTATIONS];

#[derive(Debug, Clone, Default)]
pub struct LevelMetrics {
    pub permutations: MetricsPermutations,
}

#[derive(Debug, Clone, Default)]
pub struct LevelMetricsSet {
    pub n_total: u32,
    pub n_empty: u32,
    pub n_nonempty: u32,
    pub n_interactive: u32,
    pub n_noninteractive: u32,
    pub n_collision: u32,
    pub n_collisionless: u32,
    pub percent_total: f32,
    pub percent_empty: f32,
    pub percent_nonempty: f32,
    pub percent_interactive: f32,
    pub percent_noninteractive: f32,
    pub percent_collision: f32,
    pub percent_collisionless: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Total,
    Empty,
    Nonempty,
    Interactive,
    Noninteractive,
    Collision,
    Collisionless,
}

impl Metric {
    pub fn display(&self) -> &'static str {
        match self {
            Metric::Total => "Total",
            Metric::Empty => "Empty",
            Metric::Nonempty => "Nonempty",
            Metric::Interactive => "Interactive",
            Metric::Noninteractive => "Noninteractive",
            Metric::Collision => "Collision",
            Metric::Collisionless => "Collisionless",
        }
    }
    
    pub fn invert(&mut self) {
        *self = self.inverted();
    }
    
    pub fn inverted(&self) -> Self {
        match self {
            Metric::Total => Metric::Total,
            Metric::Empty => Metric::Nonempty,
            Metric::Nonempty => Metric::Empty,
            Metric::Interactive => Metric::Noninteractive,
            Metric::Noninteractive => Metric::Interactive,
            Metric::Collision => Metric::Collisionless,
            Metric::Collisionless => Metric::Collision,
        }
    }
}

impl fmt::Display for Metric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display())
    }
}

impl LevelMetricsSet {
    pub fn count(&self, metric: Metric) -> u32 {
        match metric {
            Metric::Total => self.n_total,
            Metric::Empty => self.n_empty,
            Metric::Nonempty => self.n_nonempty,
            Metric::Interactive => self.n_interactive,
            Metric::Noninteractive => self.n_noninteractive,
            Metric::Collision => self.n_collision,
            Metric::Collisionless => self.n_collisionless,
        }
    }
    
    pub fn percent(&self, metric: Metric) -> f32 {
        match metric {
            Metric::Total => self.percent_total,
            Metric::Empty => self.percent_empty,
            Metric::Nonempty => self.percent_nonempty,
            Metric::Interactive => self.percent_interactive,
            Metric::Noninteractive => self.percent_noninteractive,
            Metric::Collision => self.percent_collision,
            Metric::Collisionless => self.percent_collisionless,
        }
    }
}

impl LevelMetrics {
    pub fn count(&self, metric: Metric, flags: AnalysisFlags) -> u32 {
        let metrics = &self.permutations[flags.bits() as usize];
        metrics.count(metric)
    }
    
    pub fn percent(&self, metric: Metric, flags: AnalysisFlags) -> f32 {
        let metrics = &self.permutations[flags.bits() as usize];
        metrics.percent(metric)
    }
    
    pub fn grand_total(&self) -> u32 {
        self.permutations[0].n_total
    }
}
