use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Invalid maker")]
    InvalidMaker,
    #[msg("Invalid Mint a")]
    InvalidMintA,
    #[msg("Invalid Mint b")]
    InvalidMintB,
}