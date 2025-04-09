pub use crate::{state::*};
use crate::error::ErrorCode;
use anchor_spl::{
    token::{Transfer, Burn, Mint, MintTo, Token, TokenAccount},
    associated_token::{AssociatedToken}
};
use anchor_lang::prelude::*;


#[derive(Accounts)]
pub struct DepositTokenOwnerCtx <'info> {
    #[account(
        init_if_needed,
        seeds=[b"token-vault"],
        bump,
        payer=signer,
        token::mint=cray_token_mint,
        token::authority=global_account,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Account<'info, GlobalAccount>,

    #[account(
        mut,
        associated_token::mint=cray_token_mint,
        associated_token::authority=signer,
    )]
    pub sender_token_account: Account<'info, TokenAccount>,
    pub cray_token_mint: Account<'info, Mint>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}


pub fn handler(ctx: Context<DepositTokenOwnerCtx>, amount: u64) -> Result<()> {
    require!(ctx.accounts.cray_token_mint.key() == ctx.accounts.global_account.cray_token_mint, ErrorCode::CrayTokenNotCorrect);

    let transfer_instruction = Transfer {
        from: ctx.accounts.sender_token_account.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_instruction,
    );
    anchor_spl::token::transfer(cpi_ctx, amount)?;
    Ok(())
}