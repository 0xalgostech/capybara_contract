pub use crate::{ constants::*, error::*, instructions::*, state::* };
use crate::error::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::{ mint_to, Mint, MintTo, Token, TokenAccount };
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::metadata::MetadataAccount;
use mpl_token_metadata::ID;

#[derive(Accounts)]
pub struct BreedCtx<'info> {
    #[account(
        mut,
        seeds = [b"global-account"],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    pub father_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint=father_mint,
        associated_token::authority=signer
    )]
    pub father_token_account: Account<'info, TokenAccount>,
    #[account(
        seeds = [b"metadata", mpl_token_metadata::ID.as_ref(), father_mint.key().as_ref()],
        bump,
        seeds::program = mpl_token_metadata::ID
    )]
    pub father_metadata: Account<'info, MetadataAccount>,
    pub mother_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint=mother_mint,
        associated_token::authority=signer
    )]
    pub mother_token_account: Account<'info, TokenAccount>,
    #[account(
        seeds = [b"metadata", mpl_token_metadata::ID.as_ref(), mother_mint.key().as_ref()],
        bump,
        seeds::program = mpl_token_metadata::ID
    )]
    pub mother_metadata: Account<'info, MetadataAccount>,
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"breed_data", father_mint.key().as_ref(), mother_mint.key().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<BreedDataAccount>()
    )]
    pub breed_data_account: Account<'info, BreedDataAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<BreedCtx>) -> Result<()> {
    let mut collection = ctx.accounts.father_metadata.collection.clone().unwrap().key;
    let mut verified = ctx.accounts.father_metadata.collection.clone().unwrap().verified;
    require!(
        collection == ctx.accounts.global_account.collection && verified,
        ErrorCode::CollectionError
    );

    collection = ctx.accounts.mother_metadata.collection.clone().unwrap().key;
    verified = ctx.accounts.mother_metadata.collection.clone().unwrap().verified;
    require!(
        collection == ctx.accounts.global_account.collection && verified,
        ErrorCode::CollectionError
    );

    ctx.accounts.breed_data_account.father = ctx.accounts.father_mint.key();
    ctx.accounts.breed_data_account.mother = ctx.accounts.mother_mint.key();
    Ok(())
}
