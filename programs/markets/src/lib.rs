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
            ctx.accounts.handler(new_config, ctx.bumps.config)
        }

    pub fn nominate_configure(
        ctx: Context<NominateAuthority> new_admin: Pubkey) -> Result<()> {
        ctx.accounts.process(new_admin)
        
        }

    pub fn accept_configure(
        ctx: Context<AcceptAuthority>) -> Result<()> {
        ctx.accounts.process()
        }
}

#[derive(Accounts)]
pub struct Initialize {}
