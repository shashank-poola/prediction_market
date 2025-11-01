use anchor_lang::prelude::*;

pub use PredictionMarketError::*;

#[error_code]

pub enum PredictionMarketError {
    #[msg("message is too small and invalid")]
    ValueTooSmall,
}