use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::vesting_state::*;

#[derive(Accounts)]
pub struct FundVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>, // The admin (the person funding the vault)

    #[account(
        seeds = [b"vesting"], // We reference the main vesting state PDA
        bump = vesting_state.bump,
    )]
    pub vesting_state: Account<'info, VestingState>,

    #[account(
        mut, 
        address = vesting_state.vault // Ensures we are sending to the CORRECT vault
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub sender_tokens: Account<'info, TokenAccount>, // personal token wallet

    pub token_program: Program<'info, Token>, // The program that handles the transfer
}

pub fn handler(ctx: Context<FundVault>, amount: u64) -> Result<()> {
    // we move tokens from the admin to the VAULT
    
    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.sender_tokens.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        ),
        amount
    )?;
    
    Ok(())
}