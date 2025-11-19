
use anchor_lang::prelude::*;
use anchor_spl::token_interface::*;


pub fn transfer_tokens<'info>(from:&InterfaceAccount<'info,TokenAccount>,to:&InterfaceAccount<'info,TokenAccount>,mint:&InterfaceAccount<'info,Mint>,authority:&Signer<'info>,amount:&u64,token_program:&Interface<'info,TokenInterface>)->Result<()>{

    let accounts_invoved_in_trasaction = TransferChecked{
        from:from.to_account_info(),
        mint:mint.to_account_info(),
        authority:authority.to_account_info(),
        to:to.to_account_info()
    };

    let cpi_context = CpiContext::new(token_program.to_account_info(), accounts_invoved_in_trasaction);

    return transfer_checked(cpi_context, *amount, mint.decimals)


}