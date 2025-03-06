use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Not a NFT of Capybara Collection")]
    CollectionError,
}
