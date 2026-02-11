use anchor_lang::prelude::*;

use crate::state::UserAccount;

#[derive(Accounts)]
pub struct UpdateUserCallback<'info> {
    /// This check ensure that the vrf_program_identity (which is a PDA) is a singer
    /// enforcing the callback is executed by the VRF program trough CPI
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub user: Account<'info, UserAccount>,
}

impl<'info> UpdateUserCallback<'info>  {
    pub fn update_user_callback(
        &mut self,
        randomness: [u8; 32],
    ) -> Result<()> {
        let rnd_u8 = ephemeral_vrf_sdk::rnd::random_u8_with_range(&randomness, 1, 100);
        msg!("Consuming random number: {:?}", rnd_u8);
        let user = &mut self.user;
        user.data = rnd_u8;
        Ok(())
    }
}