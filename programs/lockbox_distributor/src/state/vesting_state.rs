use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VestingState {
    pub authority: Pubkey, // The wallet address of the administrator)
    pub mint: Pubkey,      // The specific token address allowed in this vault
    pub vault: Pubkey,     // The address of the token account where tokens are locked
    pub start_time: i64,   // The exact time (in seconds) the 20-minute timer starts
    pub end_time: i64,     // The exact time (in seconds) the timer ends.
    pub bump: u8,          // The security key that lets the program sign for its vault
}

#[account]
#[derive(InitSpace)]
pub struct Beneficiary {
    pub wallet: Pubkey,         // The wallet of the person receiving the tokens
    pub total_amount: u64,      // The total number of tokens they were promised
    pub claimed_amount: u64,    // How many tokens they have already withdrawn
}