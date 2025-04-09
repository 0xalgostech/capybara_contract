pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

// Re-export all modules
pub use crate::{
    constants::*,
    error::*,
    instructions::*,
    state::*,
};

declare_id!("AJh6JdyVWYBmJ4MH7ZSTLLL6V3yWDankUoH6ypDbBe2H");

#[program]
pub mod capybara_contract {
    use super::*;

    pub fn initialize(ctx: Context<InitializeCtx>, args: InitializeArgs) -> Result<()> {
        initialize::handler(ctx, args)
    }
    pub fn deposit_token_owner(ctx: Context<DepositTokenOwnerCtx>, amount: u64) -> Result<()> {
        deposit_token_owner::handler(ctx, amount)
    }
    pub fn withdraw_token(ctx: Context<WithdrawTokenCtx>, amount: u64) -> Result<()> {
        withdraw_token::handler(ctx, amount)
    }
    pub fn create_collection(ctx: Context<CreateCollectionCtx>, args: CreateCollectionArgs) -> Result<()> {
        create_collection::handler(ctx, args)
    }
    pub fn mint_nft(ctx: Context<CreateNftCtx>, nft_number: u64) -> Result<()> {
        mint_nft::handler(ctx, nft_number)
    }
    pub fn withdraw_sol(ctx: Context<WithdrawSolCtx>, amount: u64) -> Result<()> {
        withdraw_sol::handler(ctx, amount)
    }
}
