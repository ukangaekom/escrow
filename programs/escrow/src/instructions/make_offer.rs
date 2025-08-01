use anchor_lang::prelude::*;


#[derive(Accounts)]

pub struct MakeOffer{


}


pub fn make_offer(_context: Context<MakeOffer>) -> Result<()>{
    Ok(())
}