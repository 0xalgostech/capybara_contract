use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalAccount {
    pub initializer: Pubkey,
    pub initialized: bool,
    pub collection: Pubkey,
    pub cray_token_mint: Pubkey,
    pub nft_cost_lamports: u64,
    pub nft_total_supply: u64,
    pub current_nft_id: u64,
    pub middle_airdrop_amount: u64,
    pub token_withdraw_allowed: u64,
}


#[account]
#[derive(Default)]
pub struct MintStatusAccount {
    pub minted: u64
}

#[account]
#[derive(Default)]
pub struct StakedDataAccount {
    pub owner: Pubkey,
    pub mint: Pubkey
}


#[account]
#[derive(Default)]
pub struct BreedDataAccount {
    pub father: Pubkey,
    pub mother: Pubkey
}


