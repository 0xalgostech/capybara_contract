pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("GkFfeeMcTKAyLDFWQmCfa6X2DEgoYmoYi51ZUhkWrSEL");

#[program]
pub mod capybara_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, collection: Pubkey) -> Result<()> {
        initialize::handler(ctx, collection)
    }
    pub fn stake(ctx: Context<StakeCtx>) -> Result<()> {
        stake::handler(ctx)
    }
    pub fn breed(ctx: Context<BreedCtx>) -> Result<()> {
        breed::handler(ctx)
    }
}
