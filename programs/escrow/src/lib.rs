#![allow(unexpected_cfgs)]

use anchor_lang::prelud::*;
use instructions::*;


pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;


declare_id!("F4GoauSrJTPm7Q6e4MHnSo38Z5s26xYgfcBfTMpw8xTD");

#[program]
pub mod escrow {
    use super::*;

    pub fn make_offer(context: Context<MakeOffer>) -> Result<()>{
        instructions::make_offer::make_offer(context);
        

    }

    pub fn take_offer(context: Context<TakeOffer>) -> Result<()>{
        instructions::take_offer::take_offer(context);

    }


    pub fn refund_offer(context: Context<RefundOffer>)-> Result<()>{
        instructions::refund_offer::refund_offer(context);
    }




}
