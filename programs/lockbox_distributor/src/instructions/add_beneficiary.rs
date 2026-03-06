use anchor_lang::prelude::*;
use crate::state::vesting_state::*;

#[derive(Accounts)]
pub struct AddBeneficiary<'info> {
    #[account(mut)]
    pub authority: Signer<'info>, // The admin that is creating this record

    /// The wallet of the person who will eventually receive the tokens
    pub beneficiary_wallet: SystemAccount<'info>,

    #[account(
        init, // This creates a brand new account on the blockchain
        payer = authority, // The admin pays the rent for this account
        space = 8 + Beneficiary::INIT_SPACE, // allocates exactly enough room for the data
        // SEEDS: This creates a unique address for this specific user's vesting record
        seeds = [b"beneficiary", beneficiary_wallet.key().as_ref()],
        bump
    )]
    pub beneficiary_record: Account<'info, Beneficiary>,

    pub system_program: Program<'info, System>, // Required to create new accounts
}

pub fn handler(ctx: Context<AddBeneficiary>, total_amount: u64) -> Result<()> {
    // We get a writeable reference to the new record we just created
    let beneficiary = &mut ctx.accounts.beneficiary_record;

    // Set the initial data for this user
    beneficiary.wallet = ctx.accounts.beneficiary_wallet.key(); // Save their wallet address
    beneficiary.total_amount = total_amount; // Set how many tokens they get in total
    beneficiary.claimed_amount = 0; // Start at zero since they haven't withdrawn yet
    
    Ok(())
}