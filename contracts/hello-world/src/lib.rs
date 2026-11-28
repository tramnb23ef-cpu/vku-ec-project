
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    Address, Env, String,
};

// Lưu thông tin mục tiêu tiết kiệm của người dùng.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Goal {
    pub name: String,
    pub target_amount: i128,
    pub saved_amount: i128,
    pub withdrawn: bool,
    pub created_at: u64,
    pub updated_at: u64,
}

// Khóa lưu trữ dữ liệu theo địa chỉ ví.
#[contracttype]
pub enum DataKey {
    Goal(Address),
}

// Các mã lỗi của smart contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    GoalAlreadyOpen = 2,
    GoalNotFound = 3,
    GoalAlreadyWithdrawn = 4,
    GoalNotReached = 5,
    AmountOverflow = 6,
}

#[contract]
pub struct SavingGoal;

#[contractimpl]
impl SavingGoal {

    // Tạo mục tiêu tiết kiệm mới cho người dùng.
    pub fn create_goal(
        env: Env,
        user: Address,
        name: String,
        target_amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();

        if target_amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let key = DataKey::Goal(user.clone());

        let existing: Option<Goal> =
            env.storage().persistent().get(&key);

        if let Some(goal) = existing {
            if !goal.withdrawn {
                return Err(Error::GoalAlreadyOpen);
            }
        }

        let now = env.ledger().timestamp();

        let goal = Goal {
            name,
            target_amount,
            saved_amount: 0,
            withdrawn: false,
            created_at: now,
            updated_at: now,
        };

        env.storage().persistent().set(&key, &goal);

        Ok(())
    }

    // Gửi thêm tiền vào mục tiêu tiết kiệm.
    pub fn deposit(
        env: Env,
        user: Address,
        amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let key = DataKey::Goal(user.clone());

        let mut goal: Goal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::GoalNotFound)?;

        if goal.withdrawn {
            return Err(Error::GoalAlreadyWithdrawn);
        }

        goal.saved_amount = goal
            .saved_amount
            .checked_add(amount)
            .ok_or(Error::AmountOverflow)?;

        goal.updated_at = env.ledger().timestamp();

        env.storage().persistent().set(&key, &goal);

        Ok(())
    }

    // Rút toàn bộ tiền khi đã đạt mục tiêu tiết kiệm.
    pub fn withdraw(
        env: Env,
        user: Address,
    ) -> Result<i128, Error> {
        user.require_auth();

        let key = DataKey::Goal(user.clone());

        let mut goal: Goal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::GoalNotFound)?;

        if goal.withdrawn {
            return Err(Error::GoalAlreadyWithdrawn);
        }

        if goal.saved_amount < goal.target_amount {
            return Err(Error::GoalNotReached);
        }

        let amount = goal.saved_amount;

        goal.withdrawn = true;
        goal.updated_at = env.ledger().timestamp();

        env.storage().persistent().set(&key, &goal);

        Ok(amount)
    }

    // Xem thông tin và tiến độ mục tiêu của một người dùng.
    pub fn get_goal(
        env: Env,
        user: Address,
    ) -> Result<Goal, Error> {
        let key = DataKey::Goal(user);

        env.storage()
            .persistent()
            .get(&key)
            .ok_or(Error::GoalNotFound)
    }
}
