#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

// Các mã lỗi của contract (mỗi lỗi một số, bắt đầu từ 1)
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotAdmin = 3,
    InvalidAmount = 4,
    InsufficientPoints = 5,
    Paused = 6,
    BelowMinRedeem = 7,
    Overflow = 8,
}

// Thông tin chương trình tích điểm
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Program {
    pub admin: Address,
    pub min_redeem: i128,
    pub active: bool,
}

// Hồ sơ điểm của từng khách hàng
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Customer {
    pub balance: i128,
    pub redeemed: i128,
    pub last_update: u64,
}

// Khoá lưu trữ dữ liệu
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Program,
    Customer(Address),
}

const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND_TO: u32 = 400_000;

// Đọc thông tin chương trình, lỗi nếu chưa khởi tạo
fn load_program(env: &Env) -> Result<Program, Error> {
    env.storage()
        .persistent()
        .get::<DataKey, Program>(&DataKey::Program)
        .ok_or(Error::NotInitialized)
}

// Lưu thông tin chương trình và gia hạn thời gian sống của dữ liệu
fn save_program(env: &Env, program: &Program) {
    let key = DataKey::Program;
    env.storage().persistent().set(&key, program);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

// Đọc hồ sơ khách hàng, chưa có thì trả về hồ sơ 0 điểm
fn load_customer(env: &Env, customer: &Address) -> Customer {
    env.storage()
        .persistent()
        .get::<DataKey, Customer>(&DataKey::Customer(customer.clone()))
        .unwrap_or(Customer {
            balance: 0,
            redeemed: 0,
            last_update: 0,
        })
}

// Lưu hồ sơ khách hàng và gia hạn thời gian sống của dữ liệu
fn save_customer(env: &Env, customer: &Address, data: &Customer) {
    let key = DataKey::Customer(customer.clone());
    env.storage().persistent().set(&key, data);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

// Kiểm tra chữ ký và quyền chủ cửa hàng, tuỳ chọn kiểm tra chương trình đang hoạt động
fn check_admin(env: &Env, admin: &Address, need_active: bool) -> Result<Program, Error> {
    let program = load_program(env)?;
    admin.require_auth();
    if program.admin != *admin {
        return Err(Error::NotAdmin);
    }
    if need_active && !program.active {
        return Err(Error::Paused);
    }
    Ok(program)
}

#[contract]
pub struct LoyaltyPoints;

#[contractimpl]
impl LoyaltyPoints {
    // Khởi tạo chương trình một lần duy nhất với chủ cửa hàng và điểm đổi tối thiểu
    pub fn init(env: Env, admin: Address, min_redeem: i128) -> Result<(), Error> {
        admin.require_auth();
        if env.storage().persistent().has(&DataKey::Program) {
            return Err(Error::AlreadyInitialized);
        }
        if min_redeem <= 0 {
            return Err(Error::InvalidAmount);
        }
        let program = Program {
            admin,
            min_redeem,
            active: true,
        };
        save_program(&env, &program);
        Ok(())
    }

    // Chủ cửa hàng cộng điểm cho khách hàng, trả về số điểm hiện có
    pub fn add_points(
        env: Env,
        admin: Address,
        customer: Address,
        amount: i128,
    ) -> Result<i128, Error> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        check_admin(&env, &admin, true)?;
        let mut data = load_customer(&env, &customer);
        data.balance = data.balance.checked_add(amount).ok_or(Error::Overflow)?;
        data.last_update = env.ledger().timestamp();
        save_customer(&env, &customer, &data);
        Ok(data.balance)
    }

    // Chủ cửa hàng trừ điểm khi khách đổi ưu đãi, trả về số điểm còn lại
    pub fn redeem_points(
        env: Env,
        admin: Address,
        customer: Address,
        amount: i128,
    ) -> Result<i128, Error> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let program = check_admin(&env, &admin, true)?;
        if amount < program.min_redeem {
            return Err(Error::BelowMinRedeem);
        }
        let mut data = load_customer(&env, &customer);
        if amount > data.balance {
            return Err(Error::InsufficientPoints);
        }
        data.balance = data.balance.checked_sub(amount).ok_or(Error::Overflow)?;
        data.redeemed = data.redeemed.checked_add(amount).ok_or(Error::Overflow)?;
        data.last_update = env.ledger().timestamp();
        save_customer(&env, &customer, &data);
        Ok(data.balance)
    }

    // Chủ cửa hàng tạm dừng chương trình, khi dừng không cộng hay trừ điểm được
    pub fn pause(env: Env, admin: Address) -> Result<(), Error> {
        let mut program = check_admin(&env, &admin, false)?;
        program.active = false;
        save_program(&env, &program);
        Ok(())
    }

    // Chủ cửa hàng mở lại chương trình sau khi tạm dừng
    pub fn resume(env: Env, admin: Address) -> Result<(), Error> {
        let mut program = check_admin(&env, &admin, false)?;
        program.active = true;
        save_program(&env, &program);
        Ok(())
    }

    // Ai cũng xem được số điểm hiện có, điểm đã đổi và lần cập nhật cuối của khách
    pub fn get_customer(env: Env, customer: Address) -> Customer {
        load_customer(&env, &customer)
    }

    // Ai cũng xem được thông tin chương trình: chủ cửa hàng, điểm đổi tối thiểu, trạng thái
    pub fn get_program(env: Env) -> Result<Program, Error> {
        load_program(&env)
    }
}