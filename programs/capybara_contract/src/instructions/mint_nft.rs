pub use crate::{ error::*, state::* };
use crate::error::ErrorCode;

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::metadata::{
    create_master_edition_v3,
    create_metadata_accounts_v3,
    verify_collection,
    CreateMasterEditionV3,
    CreateMetadataAccountsV3,
    Metadata,
    VerifyCollection,
    mpl_token_metadata::types::{ Collection, DataV2 },
    MetadataAccount
};
use anchor_spl::token::{ mint_to, Mint, MintTo, Token, TokenAccount, Transfer };

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, CreateNFTCtx<'info>>,
    name: String,
    symbol: String,
    uri: String,
    is_free: u64
) -> Result<()> {
    require!(ctx.accounts.global_account.current_nft_id < ctx.accounts.global_account.nft_total_supply, ErrorCode::NFTTotalSupplyReached);
    require!(ctx.accounts.global_account.collection == ctx.remaining_accounts[2].key(), ErrorCode::CollectionError);
    msg!("Creating seeds");
    if is_free == 0 {
        msg!("Charging SOL fee");
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.authority.to_account_info(),
                    to: ctx.accounts.global_account.to_account_info(),
                }
            ),
            ctx.accounts.global_account.nft_cost_lamports
        )?;
        
    }

    let id_bytes = ctx.accounts.global_account.current_nft_id.to_le_bytes();
    let seeds = &["mint".as_bytes(), &id_bytes, &[ctx.bumps.mint]];
    let signer_seeds = &[&seeds[..]];

    msg!("Run mint_to");

    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                authority: ctx.accounts.authority.to_account_info(),
                to: ctx.accounts.token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
            signer_seeds
        ),
        1 // 1 token
    )?;

    msg!("Run create metadata accounts v3");

    let metadata_accounts = CreateMetadataAccountsV3 {
        mint: ctx.accounts.mint.to_account_info(),
        metadata: ctx.remaining_accounts[0].to_account_info(),
        mint_authority: ctx.accounts.authority.to_account_info(),
        payer: ctx.accounts.authority.to_account_info(),
        update_authority: ctx.accounts.authority.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };

    create_metadata_accounts_v3(
        CpiContext::new_with_signer(
            ctx.accounts.metadata_program.to_account_info(),
            metadata_accounts,
            signer_seeds
        ),
        DataV2 {
            name,
            symbol,
            uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: Some(Collection {
                key: ctx.remaining_accounts[2].key(),
                verified: false,
            }),
            uses: None,
        },
        true,
        true,
        None
    )?;

    msg!("Run create master edition v3");

    create_master_edition_v3(
        CpiContext::new_with_signer(
            ctx.accounts.metadata_program.to_account_info(),
            CreateMasterEditionV3 {
                edition: ctx.remaining_accounts[1].clone().to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                mint_authority: ctx.accounts.authority.to_account_info(),
                payer: ctx.accounts.authority.to_account_info(),
                metadata: ctx.remaining_accounts[0].clone().to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
                update_authority: ctx.accounts.authority.to_account_info(),
            },
            signer_seeds
        ),
        Some(1)
    )?;

    verify_collection(
        CpiContext::new(
            ctx.accounts.metadata_program.to_account_info(),
            VerifyCollection {
                payer: ctx.accounts.authority.to_account_info(),
                collection_mint: ctx.remaining_accounts[2].clone().to_account_info(),
                metadata: ctx.remaining_accounts[0].clone().to_account_info(),
                collection_authority: ctx.accounts.authority.to_account_info(),
                collection_metadata: ctx.remaining_accounts[3].clone().to_account_info(),
                collection_master_edition: ctx.remaining_accounts[4].clone().to_account_info(),
            }
        ),
        Some(ctx.accounts.authority.key())
    )?;

    
    let amount = (ctx.accounts.global_account.nft_total_supply * 3 / 2 - ctx.accounts.global_account.current_nft_id) / ctx.accounts.global_account.nft_total_supply * ctx.accounts.global_account.middle_airdrop_amount;
    ctx.accounts.global_account.current_nft_id += 1;

    let bump = ctx.bumps.global_account;
    let seeds = &[b"global-account".as_ref(), &[bump]];
    let signer = &[&seeds[..]];
    let transfer_instruction = Transfer {
        from: ctx.accounts.vault_token_account.to_account_info(),
        to: ctx.accounts.bounded_token_account.to_account_info(),
        authority: ctx.accounts.global_account.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_instruction,
        signer
    );
    anchor_spl::token::transfer(cpi_ctx, amount)?;
    
    msg!("Minted NFT successfully");

    Ok(())
}

#[derive(Accounts)]
pub struct CreateNFTCtx<'info> {
    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        mint::decimals = 0,
        mint::authority = authority,
        mint::freeze_authority = authority,
        seeds = ["mint".as_bytes(), global_account.current_nft_id.to_le_bytes().as_ref()],
        bump
    )]
    pub mint: Box<Account<'info, Mint>>,
    #[account(
        mut,
    )]
    /// CHECK:  
    pub token_account: UncheckedAccount<'info>,
    // #[account(
    //     init,
    //     payer = authority,
    //     associated_token::mint = mint,
    //     associated_token::authority = authority
    // )]
    // pub token_account: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        seeds=[b"token-vault"],
        bump,
    )]
    /// CHECK:
    pub vault_token_account: UncheckedAccount<'info>,
    #[account(
        init,
        seeds = [b"token-vault", mint.key().as_ref()],
        bump,
        payer = authority,
        token::mint = cray_token_mint,
        token::authority = global_account,
    )]
    pub bounded_token_account: Box<Account<'info, TokenAccount>>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub metadata_program: Program<'info, Metadata>,
    /// CHECK:
    pub cray_token_mint: UncheckedAccount<'info>,
    // #[account(
    //     mut
    // )]
    // /// CHECK:
    // pub nft_metadata: UncheckedAccount<'info>,
    // #[account(
    //     mut
    // )]
    // /// CHECK:
    // pub master_edition_account: UncheckedAccount<'info>,
    // /// CHECK:
    // pub collection_mint: UncheckedAccount<'info>,
    // /// CHECK:
    // pub collection_metadata: UncheckedAccount<'info>,
    // /// CHECK:
    // pub collection_master_edition: UncheckedAccount<'info>
}
