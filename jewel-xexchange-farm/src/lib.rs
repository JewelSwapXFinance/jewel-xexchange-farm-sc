#![no_std]

multiversx_sc::imports!();

#[multiversx_sc::contract]
pub trait JewelXexchangeFarmContract {
    #[init]
    fn init(&self) {}
}
