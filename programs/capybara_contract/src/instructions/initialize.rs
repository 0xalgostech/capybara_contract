pub use crate::{ constants::*, error::*, instructions::*, state::* };
use anchor_lang::prelude::*;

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
}

pub fn handler(ctx: Context<Initialize>, collection: Pubkey) -> Result<()> {
    ctx.accounts.global_account.initializer = ctx.accounts.signer.key();
    ctx.accounts.global_account.collection = collection;
    Ok(())
}
