use anchor_lang::prelude::*;


#[derive(Accounts)]


pub struct TakeOffer{


}

pub fn take_offer(_context: Context<MakeOffer>) -> Result<()>{
    Ok(())
}

