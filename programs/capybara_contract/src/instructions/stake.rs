pub use crate::{ constants::*, error::*, instructions::*, state::* };
use crate::error::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::{ mint_to, Mint, MintTo, Token, TokenAccount, Transfer };
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::metadata::MetadataAccount;
use mpl_token_metadata::ID;

#[derive(Accounts)]
pub struct StakeCtx<'info> {
    #[account(
        mut,
        seeds = [b"global-account"],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    pub nft_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint=nft_mint,
        associated_token::authority=signer
    )]
    pub nft_token_account: Box<Account<'info, TokenAccount>>,
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"staked_data", nft_mint.key().as_ref(), signer.key().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<StakedDataAccount>()
    )]
    pub staked_data_account:Box<Account<'info, StakedDataAccount>>,
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"staked_nft", nft_mint.key().as_ref(), signer.key().as_ref()],
        bump,
        token::mint = nft_mint,
        token::authority = global_account
    )]
    pub staked_nft_token_account: Box<Account<'info, TokenAccount>>,
    #[account(
        seeds = [b"metadata", mpl_token_metadata::ID.as_ref(), nft_mint.key().as_ref()],
        bump,
        seeds::program = mpl_token_metadata::ID
    )]
    pub nft_metadata: Box<Account<'info, MetadataAccount>>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<StakeCtx>) -> Result<()> {
    let collection = ctx.accounts.nft_metadata.collection.clone().unwrap().key;
    let verified = ctx.accounts.nft_metadata.collection.clone().unwrap().verified;
    require!(
        collection == ctx.accounts.global_account.collection && verified,
        ErrorCode::CollectionError
    );

    let transfer_instruction = Transfer {
        from: ctx.accounts.nft_token_account.to_account_info(),
        to: ctx.accounts.staked_nft_token_account.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_instruction
    );
    anchor_spl::token::transfer(cpi_ctx, 1)?;
    ctx.accounts.staked_data_account.mint = ctx.accounts.nft_mint.key();
    ctx.accounts.staked_data_account.owner = ctx.accounts.signer.key();
    Ok(())
}
