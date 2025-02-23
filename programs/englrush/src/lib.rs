use anchor_lang::prelude::*;

declare_id!("5xTn943ecFsgAstiLRYKSkaXykS7tfrPZoyWicVUPz4K");

#[program]
// rename it
pub mod englrush {
    use super::*;

    pub fn create_topic(ctx: Context<CreateTopic>, id: u64, name: String) -> Result<()> {
        let topic = &mut ctx.accounts.topic;

        // topic.set_inner(Topic {
        //     id,
        //     name,
        //     owner: ctx.accounts.owner.key(),
        //     word_count: 0,
        // });

        topic.id = id;
        topic.name = name;
        // topic.owner = ctx.accounts.owner.key();
        topic.word_count = 0;

        Ok(())
    }

    pub fn update_topic(ctx: Context<UpdateTopic>, _id: u64, name: String) -> Result<()> {
        let topic = &mut ctx.accounts.topic;

        topic.name = name;

        Ok(())
    }

    pub fn delete_topic(_ctx: Context<DeleteTopic>, _id: u64) -> Result<()> {
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Topic {
    pub id: u64,

    #[max_len(32)]
    pub name: String,

    // pub owner: Pubkey,
    pub word_count: u16,
}

#[derive(Accounts)]
#[instruction(id: u64, name: String)]
pub struct CreateTopic<'info> {
    #[account(
        init,
        seeds = [b"topic", id.to_le_bytes().as_ref()], // if we use owner key,topic can be user by multiple owners
        payer = owner,
        space = 8 + Topic::INIT_SPACE,
        bump
    )]
    pub topic: Account<'info, Topic>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct UpdateTopic<'info> {
    #[account(
        mut,
        seeds = [b"topic", id.to_le_bytes().as_ref()],
        realloc = 8 + Topic::INIT_SPACE,
        realloc::payer = owner,
        realloc::zero =  true,
        bump
    )]
    pub topic: Account<'info, Topic>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct DeleteTopic<'info> {
    #[account(
        mut,
        seeds = [b"topic", id.to_le_bytes().as_ref()],
        close = owner,
        bump,
    )]
    pub topic: Account<'info, Topic>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}
