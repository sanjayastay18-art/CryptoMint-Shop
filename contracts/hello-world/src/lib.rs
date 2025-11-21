#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const SHOP_ITEM: Symbol = symbol_short!("SHOPITEM");

#[contracttype]
#[derive(Clone)]
pub struct MintedItem {
    pub item_id: u64,
    pub owner: Symbol,
    pub item_name: Symbol,
    pub price: u64,
    pub minted: bool,
}

#[contract]
pub struct CryptoMintShop;

#[contractimpl]
impl CryptoMintShop {
    // Mint a new item in the shop
    pub fn mint_item(env: Env, item_id: u64, item_name: Symbol, price: u64, owner: Symbol) {
        let item = MintedItem {
            item_id,
            owner,
            item_name,
            price,
            minted: true,
        };
        env.storage().instance().set(&item_id, &item);
    }

    // Transfer ownership of a minted item
    pub fn transfer_item(env: Env, item_id: u64, new_owner: Symbol) {
        let mut item: MintedItem = env.storage().instance().get(&item_id).unwrap();
        assert!(item.minted, "Item does not exist");
        item.owner = new_owner;
        env.storage().instance().set(&item_id, &item);
    }

    // Get item details by item ID
    pub fn get_item(env: Env, item_id: u64) -> Option<MintedItem> {
        env.storage().instance().get(&item_id)
    }

    // Check who owns a specific item
    pub fn get_owner(env: Env, item_id: u64) -> Symbol {
        let item: MintedItem = env.storage().instance().get(&item_id).unwrap();
        item.owner
    }
}
