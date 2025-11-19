pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;


declare_id!("7bMZtKnco5zQVpYq14s8ukS8oRWZ4PxrNQ8GKSsGZoS5");

#[program]
pub mod swap {
    use super::*;

    pub fn make_offer(ctx:Context<MakeOffer>,token_b_wanted_amount:u64,id:u64,token_a_offered_amount:u64)->Result<()>{
            instructions::make_offer::send_offered_tokens_to_vault(&ctx, token_a_offered_amount)?;
            return instructions::make_offer::create_offer(ctx, id, token_b_wanted_amount)
           
    }
}
