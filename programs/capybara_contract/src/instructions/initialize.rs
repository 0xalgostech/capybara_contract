pub use crate::{ constants::*, error::*, instructions::*, state::* };
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"global-account"],
        bump,
        space = 8 + std::mem::size_of::<GlobalAccount>()
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub cray_token_mint: Account<'info, Mint>,
}

pub fn handler(ctx: Context<Initialize>, collection: Pubkey) -> Result<()> {
    ctx.accounts.global_account.initializer = ctx.accounts.signer.key();
    ctx.accounts.global_account.collection = collection;
    ctx.accounts.global_account.nft_cost_lamports = 1_000_000_000;
    ctx.accounts.global_account.current_nft_id = 0;
    ctx.accounts.global_account.cray_token_mint = ctx.accounts.cray_token_mint.key();
    ctx.accounts.global_account.nft_total_supply = 6666;
    Ok(())
}
