use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken, token_interface::{Mint,TokenAccount,TokenInterface,CloseAccount,TransferChecked,transfer_checked,close_account}
};

use crate::{ Offer, transfer_tokens};


#[derive(Accounts)]
pub struct TakeOffer<'info>{

    #[account(mut)]
    pub taker:Signer<'info>,

    #[account(mint::token_program=token_program)]
    pub token_mint_a:InterfaceAccount<'info,Mint>,

    #[account(mint::token_program=token_program)]
    pub token_mint_b:InterfaceAccount<'info,Mint>,

    
    #[account(mut)]
    pub maker:SystemAccount<'info>,

    #[account(init,payer=taker,associated_token::mint=token_mint_a,associated_token::authority=taker,associated_token::token_program=token_program)]
    pub taker_token_account_a:InterfaceAccount<'info,TokenAccount>,

    #[account(mut,associated_token::mint=token_mint_b,associated_token::authority=maker,associated_token::token_program=token_program)]
    pub taker_token_account_b:InterfaceAccount<'info,TokenAccount>,

    #[account(init,payer=taker,associated_token::mint=token_mint_b,associated_token::authority=maker,associated_token::token_program=token_program)]
    pub maker_token_account_b:InterfaceAccount<'info,TokenAccount>,

    #[account(mut,close=maker,has_one=maker,has_one=token_mint_a,has_one=token_mint_b,seeds=[b"offer",maker.key().as_ref(),offer.id.to_le_bytes().as_ref()],bump=offer.bump)]
    pub offer:Account<'info,Offer>,

    #[account(mut,associated_token::mint=token_mint_a,associated_token::authority=offer,associated_token::token_program=token_program)]
    pub vault:InterfaceAccount<'info,TokenAccount>,

    pub system_program:Program<'info,System>,

    pub token_program:Interface<'info,TokenInterface>,

    pub associated_token_program:Program<'info,AssociatedToken>
}


pub fn transfer_wanted_tokens_to_maker<'info>(ctx:Context<TakeOffer>,token_b_wanted_amount:&u64)->Result<()>{

    return transfer_tokens(&ctx.accounts.taker_token_account_b, &ctx.accounts.maker_token_account_b, &ctx.accounts.token_mint_b, &ctx.accounts.taker, &token_b_wanted_amount, &ctx.accounts.token_program);

}


pub fn close_vault<'info>(ctx:Context<TakeOffer>)->Result<()>{


    let binding: Pubkey = ctx.accounts.maker.to_account_info().key();
    let seeds:&[&[u8]] = &[b"offer",binding.as_ref(),&ctx.accounts.offer.id.to_le_bytes()[..],&[ctx.accounts.offer.bump]];
    let signer_seeds = [&seeds[..]];

    let accounts_for_transfer = TransferChecked{
        from:ctx.accounts.vault.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.offer.to_account_info(),
        to:ctx.accounts.taker.to_account_info()
    };

    let cpi_context = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), accounts_for_transfer, &signer_seeds);

    let _ =transfer_checked(cpi_context, ctx.accounts.vault.amount, ctx.accounts.token_mint_a.decimals);


    let accunts_invovled_in_closing = CloseAccount{
        account:ctx.accounts.vault.to_account_info(),
        destination:ctx.accounts.taker.to_account_info(),
        authority:ctx.accounts.offer.to_account_info()
    };

    let cpi_context = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), accunts_invovled_in_closing,&signer_seeds);

    return close_account(cpi_context);


}