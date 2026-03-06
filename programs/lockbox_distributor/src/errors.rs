use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("There are no tokens available to claim at this time.")]
    NothingToClaim, 
    
    #[msg("Unauthorized: Only the admin can perform this action.")]
    Unauthorized, 

    #[msg("The vesting period has not started yet.")]
    VestingNotStarted,

    #[msg("Calculation overflow occurred during vesting math.")]
    MathOverflow, 

    #[msg("The beneficiary has already claimed all their allocated tokens.")]
    FullyClaimed, 
}