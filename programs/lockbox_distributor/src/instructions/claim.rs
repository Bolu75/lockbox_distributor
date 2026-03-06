use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::vesting_state::*;
use crate::errors::ErrorCode;

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub beneficiary: Signer<'info>, // The person trying to withdraw their tokens

    #[account(
        seeds = [b"vesting"], // We need the global state to know when the timer started
        bump = vesting_state.bump
    )]
    pub vesting_state: Account<'info, VestingState>,

    #[account(
        mut,
        seeds = [b"beneficiary", beneficiary.key().as_ref()], // This person's specific data
        bump,
    )]
    pub beneficiary_record: Account<'info, Beneficiary>,

    #[account(mut, address = vesting_state.vault)] // the secure vault where tokens are kept
    pub vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub beneficiary_ata: Account<'info, TokenAccount>, // the user's wallet to receive tokens

    pub token_program: Program<'info, Token>, // the standard program that moves tokens
}

pub fn handler(ctx: Context<Claim>) -> Result<()> {
    let clock = Clock::get()?; // Get the current blockchain time
    let now = clock.unix_timestamp;
    let state = &ctx.accounts.vesting_state;
    let record = &mut ctx.accounts.beneficiary_record;

    //the unlock math
    // Calculate how many seconds have passed since the start
    let elapsed = (now - state.start_time).max(0);
    
    let total_unlocked = if now >= state.end_time {
        // If 20 minutes have passed, they get 100% of their tokens
        record.total_amount
    } else {
        // Otherwise, they get a percentage based on time: (Total * Time) / 1200 seconds
        (record.total_amount as u128 * elapsed as u128 / 1200 as u128) as u64
    };

    // Calculate what is left to claim (Unlocked minus what they already took)
    let claimable = total_unlocked.saturating_sub(record.claimed_amount);
    
    // Stop the transaction if there is nothing to withdraw yet
    require!(claimable > 0, ErrorCode::NothingToClaim);

    // the PDA SIGNER logic
    // The Program (not a person) needs to sign to move tokens out of the vault
    let seeds = &[
        b"vesting".as_ref(),
        &[state.bump],
    ];
    let signer = &[&seeds[..]];

    // move the tokens from the vault to the beneficiary's wallet
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.beneficiary_ata.to_account_info(),
                authority: ctx.accounts.vesting_state.to_account_info(),
            },
            signer
        ),
        claimable
    )?;

    // Update the record so they can't claim the same tokens twice
    record.claimed_amount += claimable;
    
    Ok(())
}