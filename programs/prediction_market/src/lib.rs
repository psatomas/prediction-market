use anchor_lang::prelude::*;

declare_id!("Cqv5E6wEwLwWvi5PHFsmxHwJJhgqmDv3py5XCtwaK7yy");

#[program]
pub mod prediction_market {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
