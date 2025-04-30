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

declare_id!("9NTt8AW8aMmhyGYy9ffQjNsMqx34SryqS6JKSLX1bnZy");

#[program]
pub mod capybara_contract {
    use super::*;

    pub fn initialize(ctx: Context<InitializeCtx>, args: InitializeArgs) -> Result<()> {
        initialize::handler(ctx, args)
    }
    pub fn deposit_token_owner(ctx: Context<DepositTokenOwnerCtx>, amount: u64) -> Result<()> {
        deposit_token_owner::handler(ctx, amount)
    }
    pub fn deposit_token(ctx: Context<DepositTokenCtx>, amount: u64) -> Result<()> {
        deposit_token::handler(ctx, amount)
    }
    pub fn withdraw_token(ctx: Context<WithdrawTokenCtx>, amount: u64) -> Result<()> {
        withdraw_token::handler(ctx, amount)
    }
    pub fn create_collection(ctx: Context<CreateCollectionCtx>, args: CreateCollectionArgs) -> Result<()> {
        create_collection::handler(ctx, args)
    }
    pub fn create_collection_blessing(ctx: Context<CreateBlessingCollectionCtx>, args: CreateBlessingCollectionArgs) -> Result<()> {
        create_collection_blessing::handler(ctx, args)
    }
    pub fn mint_nft(ctx: Context<CreateNftCtx>, args: CreateNftArgs) -> Result<()> {
        mint_nft::handler(ctx, args)
    }
    pub fn mint_blessing_nft<'info>(ctx: Context<'_, '_, '_, 'info, CreateBlessingNftCtx<'info>>, args: CreateBlessingNftArgs, pro_pass_info: ProPassInfo) -> Result<()> {
        mint_blessing_nft::handler(ctx, args, pro_pass_info)
    }
    pub fn withdraw_sol(ctx: Context<WithdrawSolCtx>, amount: u64) -> Result<()> {
        withdraw_sol::handler(ctx, amount)
    }
}
