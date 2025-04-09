pub use crate::{state::*};
use crate::error::ErrorCode;
use anchor_spl::{
    token::{Transfer, Burn, Mint, MintTo, Token, TokenAccount},
    associated_token::{AssociatedToken}
};
use anchor_lang::prelude::*;
use mpl_core::accounts::BaseAssetV1;


#[derive(Accounts)]
pub struct WithdrawTokenCtx <'info> {
    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Account<'info, GlobalAccount>,
    #[account(
        mut,
        seeds = [b"token-vault", nft_mint.key().as_ref()],
        bump
    )]
    pub bounded_token_account: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = signer,
        token::mint = cray_token_mint,
        token::authority = signer
    )]
    pub receiver_token_account: Box<Account<'info, TokenAccount>>,
    #[account(mut)]
    pub nft_mint: Account<'info, BaseAssetV1>,
    pub cray_token_mint: Account<'info, Mint>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}


pub fn handler(ctx: Context<WithdrawTokenCtx>, amount: u64) -> Result<()> {
    require!(ctx.accounts.cray_token_mint.key() == ctx.accounts.global_account.cray_token_mint, ErrorCode::CrayTokenNotCorrect);
    require!(ctx.accounts.nft_mint.owner == ctx.accounts.signer.key(), ErrorCode::NftOwnerError);

    let transfer_instruction = Transfer {
        from: ctx.accounts.bounded_token_account.to_account_info(),
        to: ctx.accounts.receiver_token_account.to_account_info(),
        authority: ctx.accounts.global_account.to_account_info(),
    };
    let signer_seeds = &[b"global-account".as_ref(), &[ctx.bumps.global_account]];
    let signer = &[&signer_seeds[..]];

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_instruction,
        signer
    );
    anchor_spl::token::transfer(cpi_ctx, amount)?;
    Ok(())
}