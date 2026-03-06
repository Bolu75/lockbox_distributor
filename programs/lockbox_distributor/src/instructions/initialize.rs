use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::vesting_state::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>, // the admin who starts the vesting program

    #[account(
        init, // creates the main vesting state account
        payer = authority,
        space = 8 + VestingState::INIT_SPACE, // allocates space for the data
        seeds = [b"vesting"], // the required seed
        bump
    )]
    pub vesting_state: Account<'info, VestingState>,

    pub mint: Account<'info, Mint>, // the capquant token being locked

    #[account(
        init,
        payer = authority,
        token::mint = mint,
        token::authority = vesting_state, // the PDA owns this vault
    )]
    pub vault: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let clock = Clock::get()?; // gets the current time from the blockchain
    let state = &mut ctx.accounts.vesting_state;
    
    state.authority = ctx.accounts.authority.key();
    state.mint = ctx.accounts.mint.key();
    state.vault = ctx.accounts.vault.key();
    
    // START TIME: Right now
    state.start_time = clock.unix_timestamp;
    
    // END TIME: Exactly 20 minutes (1200 seconds) from now
    state.end_time = clock.unix_timestamp + 1200; 

    // SAVE BUMP: needed to sign for transfers later
    state.bump = ctx.bumps.vesting_state;

    Ok(())
}