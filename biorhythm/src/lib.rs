//! Biorhythm calculator — physical, emotional, and intellectual cycles.

pub mod cli;
pub mod errors;
pub mod processor;

pub use errors::BiorhythmError;
pub use processor::{
    BiorhythmResult, EMOTIONAL_CYCLE, INTELLECTUAL_CYCLE, PHYSICAL_CYCLE, calculate_biorhythm,
    compute, days_since_birth, parse_date,
};
