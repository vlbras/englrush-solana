use anchor_lang::prelude::*;

declare_id!("5xTn943ecFsgAstiLRYKSkaXykS7tfrPZoyWicVUPz4K");

#[program]
pub mod englrush {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
