pub use crate::{ constants::*, error::*, instructions::*, state::* };
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
#[derive(Accounts)]
pub struct InitializeCtx<'info> {
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"global-account"],
        bump,
        space = 8 + std::mem::size_of::<GlobalAccount>() + 50
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeCtx>, args: InitializeArgs) -> Result<()> {
    ctx.accounts.global_account.initializer = ctx.accounts.signer.key();
    ctx.accounts.global_account.current_nft_id = 0;
    ctx.accounts.global_account.nft_cost_lamports = args.nft_cost_lamports;
    ctx.accounts.global_account.cray_token_mint = args.cray_token_mint;
    ctx.accounts.global_account.nft_total_supply = args.nft_total_supply;
    ctx.accounts.global_account.middle_airdrop_amount = args.middle_airdrop_amount;
    ctx.accounts.global_account.json_uri_prefix = args.json_uri_prefix;
    ctx.accounts.global_account.nft_name_prefix = args.nft_name_prefix;
    Ok(())
}


#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct InitializeArgs {
    pub nft_cost_lamports: u64,
    pub nft_total_supply: u64,
    pub middle_airdrop_amount: u64,
    pub cray_token_mint: Pubkey,
    pub json_uri_prefix: String,
    pub nft_name_prefix: String
}
