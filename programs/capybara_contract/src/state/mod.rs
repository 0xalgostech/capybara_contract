use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalAccount {
    pub initializer: Pubkey,
    pub collection: Pubkey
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
