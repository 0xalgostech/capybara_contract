pub use crate::{ error::*, state::* };
use crate::error::ErrorCode;

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use mpl_core::{ accounts::BaseCollectionV1, instructions::{CreateV2CpiBuilder, WriteExternalPluginAdapterDataV1CpiBuilder}, types::{Creator, Royalties, RuleSet}, ID as MPL_CORE_ID };
use mpl_core::types::{
    Attribute,
    Attributes,
    FreezeDelegate,
    Plugin,
    PluginAuthorityPair,
    PluginAuthority,
};

use anchor_spl::token::{ mint_to, Mint, MintTo, Token, TokenAccount, Transfer };

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CreateNftArgs {
    name: String,
    uri: String,
    nft_number: u64,
    sex: String,
    speed: String,
    swimming: String,
    grazing: String,
    social: String,
    chill: String,
    curiosity: String,
    size: String,
    faction: String,
    realm_affiliation: String,
    rarity_score: String,
}

pub fn handler(ctx: Context<CreateNftCtx>, args: CreateNftArgs) -> Result<()> {
    require!(
        ctx.accounts.global_account.current_nft_id < ctx.accounts.global_account.nft_total_supply,
        ErrorCode::NFTTotalSupplyReached
    );
    require!(
        args.nft_number <= ctx.accounts.global_account.nft_total_supply && args.nft_number > 0,
        ErrorCode::InvalidNftNumber
    );
    require!(
        ctx.accounts.mint_status_account.minted == 0,
        ErrorCode::NftNumberAlreadyMinted
    );
    ctx.accounts.mint_status_account.minted = 1;

    msg!("Charging SOL fee");
    anchor_lang::system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.global_account.to_account_info(),
            }
        ),
        ctx.accounts.global_account.nft_cost_lamports
    )?;

    msg!("Transferring bounded token");
    
    let amount =
        ((ctx.accounts.global_account.nft_total_supply * 3) / 2 -
            ctx.accounts.global_account.current_nft_id)  *
        ctx.accounts.global_account.middle_airdrop_amount /
        ctx.accounts.global_account.nft_total_supply;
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

    msg!("Run mint_to");
    let clock = Clock::get()?;
    let current_timestamp = clock.unix_timestamp.to_string();

    let mut plugins: Vec<PluginAuthorityPair> = vec![];
    plugins.push(PluginAuthorityPair {
        plugin: Plugin::Attributes(Attributes {
            attribute_list: vec![
                Attribute {
                    key: "faction".to_string(),
                    value: args.faction.to_string(),
                },
                Attribute {
                    key: "realm_affiliation".to_string(),
                    value: args.realm_affiliation.to_string(),
                },
                Attribute {
                    key: "rarity_score".to_string(),
                    value: args.rarity_score.to_string(),
                },
                Attribute {
                    key: "token_amount".to_string(),
                    value: amount.to_string(),
                },
                Attribute {
                    key: "sex".to_string(),
                    value: args.sex,
                },
                Attribute {
                    key: "speed".to_string(),
                    value: args.speed,
                },
                Attribute {
                    key: "swimming".to_string(),
                    value: args.swimming,
                },
                Attribute {
                    key: "grazing".to_string(),
                    value: args.grazing,
                },
                Attribute {
                    key: "social".to_string(),
                    value: args.social,
                },
                Attribute {
                    key: "chill".to_string(),
                    value: args.chill,
                },
                Attribute {
                    key: "curiosity".to_string(),
                    value: args.curiosity,
                },
                Attribute {
                    key: "size".to_string(),
                    value: args.size,
                },
                Attribute {
                    key: "breeding_capacity".to_string(),
                    value: String::from("0"),
                },
                Attribute {
                    key: "timestamp".to_string(),
                    value: current_timestamp,
                },
            ],
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });

    let nft_name = args.name;
    let nft_uri = args.uri;
    let signer_seeds = &[b"global-account".as_ref(), &[ctx.bumps.global_account]];

    CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.nft_mint.to_account_info())
        .collection(Some(&ctx.accounts.collection.to_account_info()))
        .payer(&ctx.accounts.payer.to_account_info())
        .authority(Some(&ctx.accounts.global_account.to_account_info()))
        .owner(Some(&ctx.accounts.payer.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        .name(nft_name)
        .uri(nft_uri)
        .plugins(plugins)
        .invoke_signed(&[signer_seeds])?;

    msg!("Minted NFT successfully");

    Ok(())
}

#[derive(Accounts)]
#[instruction(args: CreateNftArgs)]
pub struct CreateNftCtx<'info> {
    #[account(mut)]
    pub nft_mint: Signer<'info>,
    #[account(mut)]
    pub collection: Account<'info, BaseCollectionV1>,
    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds=[b"token-vault"],
        bump,
    )]
    /// CHECK:
    pub vault_token_account: UncheckedAccount<'info>,
    #[account(
        init,
        seeds = [b"token-vault", nft_mint.key().as_ref()],
        bump,
        payer = payer,
        token::mint = cray_token_mint,
        token::authority = global_account
    )]
    pub bounded_token_account: Box<Account<'info, TokenAccount>>,
    #[account(
        init,
        seeds = [b"mint-status", args.nft_number.to_be_bytes().as_ref()],
        bump,
        payer=payer,
        space = 8 + std::mem::size_of::<MintStatusAccount>()
    )]
    pub mint_status_account: Box<Account<'info, MintStatusAccount>>,
    /// CHECK:
    pub cray_token_mint: UncheckedAccount<'info>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,
}

