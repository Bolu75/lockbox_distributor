#![allow(unexpected_cfgs)]
use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;


declare_id!("CULJ6Ms54ezp4evGn1orDz315VHDu3P6kfCe3njiiVzf"); 

#[program]
pub mod lockbox_distributor {
    use super::*;
    
    // Explicitly re-exporting modules for the Anchor 0.30.1 macro
    pub use crate::instructions::initialize::*;
    pub use crate::instructions::fund_vault::*;
    pub use crate::instructions::add_beneficiary::*;
    pub use crate::instructions::claim::*;
    pub use crate::instructions::close::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handler(ctx)
    }

    pub fn fund_vault(ctx: Context<FundVault>, amount: u64) -> Result<()> {
        crate::instructions::fund_vault::handler(ctx, amount)
    }

    pub fn add_beneficiary(ctx: Context<AddBeneficiary>, total_amount: u64) -> Result<()> {
        crate::instructions::add_beneficiary::handler(ctx, total_amount)
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        crate::instructions::claim::handler(ctx)
    }

    pub fn close(ctx: Context<CloseLockbox>) -> Result<()> {
        crate::instructions::close::handler(ctx)
    }
}