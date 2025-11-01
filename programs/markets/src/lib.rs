use anchor_lang::prelude::*;
pub mod Initialize;
pub mod errors;
pub mod utils;
pub use initilalize::*;


declare_id!("7Gop8CnJBjX6nfnnxVibLEdgYYCvWokW15ZbPHT2FHS");

#[program]
pub mod markets {
    use super::*;

    pub fn configure(
        ctx: Context<ConfigureMarket> new_config: Config) -> Result<()> {
            msg!("configuring: {:?}", new_config);
        }
}

#[derive(Accounts)]
pub struct Initialize {}
