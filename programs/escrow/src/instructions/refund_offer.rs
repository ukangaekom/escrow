use anchor_lang::prelude::*;


#[derive(Accounts)]


pub struct RefundOffer{


}

pub fn refund_offer(_context: Context<MakeOffer>) -> Result<()>{
    Ok(())
}

