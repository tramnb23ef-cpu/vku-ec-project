# SavingGoal

## Project Title

**SavingGoal – A Blockchain-Based Personal Savings Goal Management Smart Contract**

## Project Description

SavingGoal is a decentralized application (DApp) smart contract built on the Stellar blockchain using Soroban. It is designed to help students manage their personal savings goals, such as saving money to purchase a laptop.

The smart contract allows each user to create one active savings goal, record multiple deposits, track their savings progress, and withdraw the accumulated amount once the target has been reached.

All savings goal information is stored on the Stellar blockchain, providing transparent and accessible records of users' savings activities.

## Project Vision

SavingGoal aims to encourage students to develop better financial discipline and achieve their personal financial goals through blockchain technology.

By using smart contracts, the project provides a transparent and decentralized way to manage savings goals without relying on a centralized intermediary.

The long-term vision is to develop SavingGoal into a practical blockchain-based savings application that supports real digital asset deposits and withdrawals.

## Key Features

- **Create Savings Goal:** Users can create a savings goal with a custom name and target amount.
- **Personal Savings Management:** Each wallet address can have only one active savings goal at a time.
- **Deposit Tracking:** Users can record multiple deposits toward their savings target.
- **Goal Progress Monitoring:** Anyone can view a user's savings goal, target amount, and accumulated savings.
- **Goal-Based Withdrawal:** Users can withdraw their accumulated savings only after reaching the target amount.
- **Withdrawal Status Tracking:** The contract records whether a savings goal has been withdrawn.
- **Access Control:** Users must authorize their own addresses when creating goals, depositing funds, and withdrawing savings.
- **Input Validation:** The contract rejects non-positive amounts and prevents integer overflow during deposits.

**Note:** The current version records savings amounts as internal accounting data on the blockchain. It does not perform actual XLM or token transfers.

## Usage Instructions

### 1. Clone the Repository

```bash
git clone <repository-url>
cd <project-folder>
```

### 2. Build the Smart Contract

Make sure Stellar CLI and the Rust toolchain are installed.

Run:

```bash
stellar contract build
```

### 3. Deploy to Stellar Testnet

```bash
stellar contract deploy --wasm target/wasm32v1-none/release/hello_world.wasm --source-account student --network testnet
```

Save the returned Contract ID for subsequent interactions.

### 4. Create a Savings Goal

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- create_goal --user student --name "Buy a Laptop" --target_amount 10000000
```

### 5. Deposit Savings

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- deposit --user student --amount 3000000
```

Users can call the `deposit` function multiple times to increase their accumulated savings.

### 6. View Savings Progress

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- get_goal --user student
```

The returned information includes the goal name, target amount, saved amount, withdrawal status, and timestamps.

### 7. Withdraw Savings

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- withdraw --user student
```

Withdrawal is permitted only when the accumulated savings are equal to or greater than the target amount.

### 8. Verify Withdrawal Status

Call `get_goal` again to check whether the `withdrawn` field has been updated to `true`.

## Future Scope

The following features are planned for future development:

- **Real Asset Integration:** Integrate Stellar Asset Contracts (SAC) to support actual XLM or token deposits and withdrawals.
- **Wallet Integration:** Connect the application to Stellar-compatible wallets for easier user authentication and interaction.
- **User Interface:** Develop a user-friendly web interface to create goals, deposit assets, and monitor savings progress.
- **Savings History:** Provide a more detailed history of individual deposit transactions.
- **Multiple Savings Goals:** Allow users to manage multiple active savings goals simultaneously.
- **Automated Notifications:** Notify users about their savings progress and goal completion.
- **Enhanced Security:** Conduct additional security testing and smart contract audits.

## Technology Stack

- **Blockchain Platform:** Stellar
- **Smart Contract Framework:** Soroban
- **Programming Language:** Rust
- **Smart Contract SDK:** soroban-sdk v29
- **Development Tools:** Stellar CLI
- **Deployment Network:** Stellar Testnet
- **Data Storage:** Soroban Persistent Storage

## Contract Detail

**Contract ID:** 

**Deployer:** 

![Contract on Stellar Expert](image.png)