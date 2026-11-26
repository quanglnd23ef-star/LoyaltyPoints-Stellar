# Project Title

**LoyaltyPoints** - a simple loyalty points ledger for a small shop, built as a smart contract on Stellar (Soroban).

## Project Description

Many customers collect loyalty points on paper slips or loose cards, which are easy to lose or miscount. LoyaltyPoints moves this record onto the Stellar blockchain so that every customer's point balance is stored in one place that anyone can check but only the shop owner can change.

The contract stores only numbers: the current points and the total points redeemed for each customer. It does **not** issue or transfer any real token.

## Project Vision

The goal is to give small shops a transparent and tamper-resistant way to keep loyalty records. A customer should never have to argue about how many points they have, and a shop owner should have a single trusted source of truth. This project is a first step: a minimal on-chain ledger that can later grow into a fuller loyalty system.

## Key Features

- **One-time setup**: the shop owner initializes the program with a minimum number of points required for each redemption. A second initialization is rejected.
- **Add points**: only the shop owner can add points to a customer's account. The amount must be greater than 0.
- **Redeem points**: only the shop owner can deduct points when a customer redeems a reward. The amount must be greater than 0, at least the program's minimum redeem amount, and not more than the customer's current balance. The deducted points are added to the customer's total redeemed.
- **Pause and resume**: the shop owner can pause the program; while paused, points cannot be added or deducted. The owner can resume it at any time.
- **Public read access**: anyone can view a customer's current points, total redeemed points and last update time, as well as the program's owner, minimum redeem amount and active status. A customer with no record simply shows 0 points.
- **Safe arithmetic and clear errors**: calculations use checked arithmetic, and every failure returns a numbered error instead of panicking.
- **Persistent storage**: all data is kept in persistent contract storage, and its time-to-live is extended on every write.

## Usage Instructions

The commands below use Windows PowerShell with the Stellar CLI. They assume a funded testnet identity named `student` and a deployed contract with the alias `my-contract`.

**1. Build the contract** (from the project root):

```powershell
stellar contract build
```

**2. Deploy to testnet** (the `.wasm` path can differ slightly between CLI versions; check the output folder of the build):

```powershell
stellar contract deploy --wasm target/wasm32v1-none/release/hello_world.wasm --source-account student --network testnet --alias my-contract
```

**3. Create a customer wallet** (optional, only needed to have a separate customer account):

```powershell
stellar keys generate customer1 --network testnet --fund
```

**4. Try the functions:**

Initialize the program with a minimum redeem amount of 50:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- init --admin student --min_redeem 50
```

View the program:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- get_program
```

Add 120 points to a customer:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- add_points --admin student --customer customer1 --amount 120
```

View the customer's points:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- get_customer --customer customer1
```

Redeem 70 points:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- redeem_points --admin student --customer customer1 --amount 70
```

Pause the program:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- pause --admin student
```

Resume the program:

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- resume --admin student
```

**5. Try a call that should fail** (redeeming more points than the customer has returns error `#5`):

```powershell
stellar contract invoke --id my-contract --source-account student --network testnet -- redeem_points --admin student --customer customer1 --amount 100
```

## Future Scope

The following ideas are **not** implemented in the current contract:

- Changing the minimum redeem amount after initialization.
- Transferring shop ownership to a new admin address.
- Support for several shops or several programs in one contract.
- Emitting events for adding and redeeming points so that apps can track activity.
- A points history or transaction log for each customer.
- Point expiry rules and bonus or tiered rewards.
- Issuing points as a real Stellar token that customers can hold and transfer.
- A simple web or mobile interface for shop owners and customers.
- A test suite and security review before any production use.

## Technology Stack

- **Blockchain**: Stellar (testnet)
- **Smart contract platform**: Soroban
- **Language**: Rust (`#![no_std]`, compiled to WebAssembly)
- **SDK**: `soroban-sdk` version 29
- **Tooling**: Stellar CLI (`stellar contract init`, `build`, `deploy`, `invoke`)
- **Environment**: Windows PowerShell

## Contract Detail

Contract ID:CARTXJ3LWHAYWOLFKOIYQI4QVU4LX4ZCEATWSYYIKT6OMAB4IAVVBDC2

Deployer:GA3UBQA2W5HK5W4LJ52W7PIZGWFA4HRQARFFJVZYNRSCUICL7QL5M3JB

![Contract on Stellar Expert](image.png)

### Functions

| Function | Parameters | Caller | Description |
|---|---|---|---|
| `init` | `admin`, `min_redeem` | Shop owner (once) | Creates the program with the minimum redeem amount; the program starts active. |
| `add_points` | `admin`, `customer`, `amount` | Shop owner | Adds points to a customer and returns the new balance. |
| `redeem_points` | `admin`, `customer`, `amount` | Shop owner | Deducts points for a redemption and returns the remaining balance. |
| `pause` | `admin` | Shop owner | Pauses the program. |
| `resume` | `admin` | Shop owner | Resumes the program. |
| `get_customer` | `customer` | Anyone | Returns `balance`, `redeemed` and `last_update`. |
| `get_program` | none | Anyone | Returns `admin`, `min_redeem` and `active`. |

### Stored Data

- **Program**: owner address, minimum redeem points, active status.
- **Customer** (one per address): current points, total redeemed points, last update time (ledger timestamp).

### Error Codes

| Code | Name | Meaning |
|---|---|---|
| 1 | `AlreadyInitialized` | The program has already been initialized. |
| 2 | `NotInitialized` | The program has not been initialized yet. |
| 3 | `NotAdmin` | The caller is not the shop owner. |
| 4 | `InvalidAmount` | The amount is 0 or negative. |
| 5 | `InsufficientPoints` | The customer does not have enough points. |
| 6 | `Paused` | The program is paused. |
| 7 | `BelowMinRedeem` | The redeem amount is below the program minimum. |
| 8 | `Overflow` | The calculation overflowed. |