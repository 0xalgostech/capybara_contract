pub use crate::{constants::*, error::*, instructions::*, state::*};
use crate::error::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::{Burn, Mint, MintTo, Token, TokenAccount};

use anchor_lang::solana_program::*;
use anchor_lang::system_program::*;

#[derive(Accounts)]
pub struct WithdrawSolCtx<'info> {
    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Account<'info, GlobalAccount>,

    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<WithdrawSolCtx>, amount: u64) -> Result<()> {
    require!(ctx.accounts.signer.key() == ctx.accounts.global_account.initializer.key(), ErrorCode::NotInitializer);

    ctx.accounts.global_account.sub_lamports(amount)?;
    ctx.accounts.signer.add_lamports(amount)?;
    Ok(())
}
