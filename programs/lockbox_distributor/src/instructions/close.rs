use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, CloseAccount};
use crate::state::vesting_state::*;
use crate::errors::ErrorCode;

#[derive(Accounts)]
pub struct CloseLockbox<'info> {
    #[account(mut)]
    pub authority: Signer<'info>, // only the admin can call this to shut it down

    #[account(
        mut,
        close = authority, // this deletes the account and sends the SOL back to the admin
        constraint = vesting_state.authority == authority.key() @ ErrorCode::Unauthorized, // to be sure it's the admin truly
        seeds = [b"vesting"],
        bump
    )]
    pub vesting_state: Account<'info, VestingState>,

    #[account(mut, address = vesting_state.vault)] // The vault account we are closing
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>, // to tell the blockchain to close the token vault
}

pub fn handler(ctx: Context<CloseLockbox>) -> Result<()> {
    
    // to ensure we dont accidentally delete the vault if tokens are still inside
    require!(ctx.accounts.vault.amount == 0, ErrorCode::NothingToClaim); 

    // Get the bump to create the PDA signature
    let bump = ctx.bumps.vesting_state;
    let seeds = &[
        b"vesting".as_ref(),
        &[bump],
    ];
    let signer = &[&seeds[..]];

    // This closes the Token Account (the vault) and sends any leftover SOL dust to the admin
    token::close_account(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            CloseAccount {
                account: ctx.accounts.vault.to_account_info(),
                destination: ctx.accounts.authority.to_account_info(),
                authority: ctx.accounts.vesting_state.to_account_info(),
            },
            signer
        )
    )?;

    Ok(())
}