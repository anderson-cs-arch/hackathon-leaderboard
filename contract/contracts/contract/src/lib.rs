#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, String, Symbol, symbol_short};

const JUDGE: Symbol = symbol_short!("JUDGE");

#[contract]
pub struct LeaderboardContract;

#[contractimpl]
impl LeaderboardContract {
    pub fn init(env: Env, judge: Address) {
        if env.storage().instance().has(&JUDGE) { panic!("Already initialized"); }
        env.storage().instance().set(&JUDGE, &judge);
    }

    pub fn add_score(env: Env, judge: Address, project_name: String, score_data: String) {
        judge.require_auth();
        let stored_judge: Address = env.storage().instance().get(&JUDGE).unwrap();
        if judge != stored_judge { panic!("Not authorized"); }
        env.storage().persistent().set(&project_name, &score_data);
    }

    pub fn get_score(env: Env, project_name: String) -> String {
        env.storage().persistent().get(&project_name).unwrap_or(String::from_str(&env, "No score found"))
    }
}
