use anchor_lang::prelude::*;

declare_id!("7BHkFDhed9JMhRjwXoGGRgTzNBWukpVe7TfmqkfNu6sZ");

#[program]
pub mod my_lending {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
