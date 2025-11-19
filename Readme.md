# Solana Token Swap Protocol

A peer-to-peer atomic token swap smart contract built on Solana using the Anchor framework. This protocol enables trustless token exchanges where users can create swap offers and fulfill each other's requests in an atomic manner.

## Table of Contents

- [Overview](#overview)
- [Key Features](#key-features)
- [Architecture](#architecture)
- [Getting Started](#getting-started)
- [How It Works](#how-it-works)
- [API Reference](#api-reference)
- [Project Structure](#project-structure)
- [Building and Testing](#building-and-testing)
- [Deployment](#deployment)

## Overview

The Swap protocol is a foundational DeFi primitive that facilitates peer-to-peer token exchanges on Solana. It uses **Program Derived Addresses (PDAs)** to create deterministic vault accounts and implements **atomic swaps** where both parties' token transfers occur simultaneously or not at all.

### Key Concepts

- **Maker**: The user who creates a swap offer by locking tokens in a vault
- **Taker**: The user who accepts the offer and completes the exchange
- **Vault**: A token account controlled by the protocol that holds offered tokens during the swap
- **Offer**: On-chain metadata describing the terms of a swap (what tokens, amounts, and who initiated it)

## Key Features

✅ **Atomic Swaps**: Both transfers happen simultaneously - no partial executions
✅ **Trustless Design**: Smart contract enforces swap rules, no intermediary needed
✅ **Flexible Tokens**: Works with any SPL token (fungible tokens on Solana)
✅ **On-Chain Offers**: Swap terms are recorded on-chain for transparency
✅ **Secure Vaults**: PDAs ensure only authorized parties can access funds
✅ **Account Cleanup**: Vaults are automatically closed after swaps complete

## Architecture

### Program Design

```
┌─────────────────────────────────────────────┐
│         Solana Token Swap Program           │
│         Built with Anchor Framework         │
└─────────────────────────────────────────────┘
                      │
        ┌─────────────┴─────────────┐
        │                           │
    ┌───▼────────────┐     ┌───────▼────┐
    │ Make Offer     │     │ Take Offer │
    │ Instruction    │     │ Instruction│
    └────┬───────────┘     └───────┬────┘
         │                         │
         ├─ Transfer Tokens to     │
         │  Vault (Token A)        │
         │                         │
         ├─ Save Offer to         │
         │  PDA Account            │
         │                         │
         └─────────────────────────┴──────┐
                                          │
                              ┌───────────▼──────────┐
                              │ Take Offer Process   │
                              ├──────────────────────┤
                              │ 1. Accept Terms      │
                              │ 2. Send Token B      │
                              │ 3. Receive Token A   │
                              │ 4. Close Vault       │
                              └──────────────────────┘
```

### Account Structure

#### Offer Account (PDA)

```rust
pub struct Offer {
    pub id: u64,                  // Unique identifier for this offer
    pub maker: Pubkey,            // Address of the offer creator
    pub token_mint_a: Pubkey,     // Token being offered
    pub token_mint_b: Pubkey,     // Token being requested
    pub token_b_wanted_amount: u64, // Exact amount of Token B needed
    pub bump: u8,                 // PDA bump seed for signer
}
```

**PDA Derivation**:
- Seeds: `["offer", maker.key, id]`
- Ensures each maker can have unique offers
- Deterministic derivation enables offchain discovery

#### Vault Account

- **Type**: SPL Token Account
- **Owner**: Offer PDA (via signing authority)
- **Purpose**: Holds offered tokens (Token A) during swap pending
- **Lifecycle**: Created during `make_offer`, destroyed during `take_offer`

## Getting Started

### Prerequisites

- **Rust**: 1.89.0 or later
- **Node.js**: 16+ for testing and client interaction
- **Solana CLI**: For cluster management and deployment
- **Anchor**: v0.32.1 (installed via npm)

### Installation

1. Clone the repository and navigate to the swap directory:
```bash
cd solana-bootcamp/swap
```

2. Install Node.js dependencies:
```bash
npm install
```

3. Build the Solana program:
```bash
anchor build
```

4. Verify build artifacts:
```bash
ls -la target/deploy/
```

## How It Works

### Step 1: Maker Creates an Offer (`make_offer`)

The maker initiates a swap by specifying:
- What token they're offering (Token A)
- What token they want in return (Token B)
- How much of Token B they need
- A unique offer ID

**Process**:
1. **Derive PDA**: Creates an offer account at `PDA("offer", maker, id)`
2. **Create Vault**: Initializes an Associated Token Account (ATA) owned by the offer PDA
3. **Transfer Tokens**: Moves offered tokens (Token A) from maker's wallet to the vault
4. **Save Metadata**: Stores offer details on-chain for discovery and validation

**Code Reference**: `programs/swap/src/instructions/make_offer.rs`

**Example Transaction Flow**:
```
Maker Wallet          Vault (Offer PDA)        Offer Account
    │                        │                      │
    │──Transfer 100 Token A──>│                      │
    │                        │                      │
    │<─────────────────────────────Save Offer────────│
    │                        │                      │
    Transaction Complete     │                      │
```

### Step 2: Taker Accepts the Offer (`take_offer`)

The taker sees an existing offer and accepts its terms by:
- Identifying the offer they want to take
- Having the requested tokens (Token B)

**Process**:
1. **Validate Offer**: Confirms the offer exists and hasn't been taken
2. **Transfer Wanted Tokens**: Sends Token B from taker's wallet to maker's wallet
3. **Withdraw Offered Tokens**: Uses Cross-Program Invocation (CPI) to withdraw Token A from vault to taker's wallet
4. **Close Vault**: Removes the vault account from the ledger, returning lamports (Solana's gas currency)
5. **Finalize**: Offer account is closed, marking the swap as complete

**Code Reference**: `programs/swap/src/instructions/take_offer.rs`

**Example Transaction Flow**:
```
Taker Wallet       Vault (Offer PDA)    Maker Wallet    Offer Account
    │                     │                   │               │
    │──Transfer 50 Token B────────────────────>│               │
    │                     │                   │               │
    │                     │<──Transfer 100 Token A──          │
    │<────────────────────                     │               │
    │                                          │               │
    │<─Close Vault & Offer Account──────────────────────────>│
    Transaction Complete
```

## API Reference

### Instruction: `make_offer`

Creates a new swap offer and locks tokens in a vault.

**Parameters**:
```rust
pub fn make_offer(
    ctx: Context<MakeOffer>,
    id: u64,                           // Unique offer identifier
    token_a_offered_amount: u64,       // Amount of Token A to lock
    token_b_wanted_amount: u64,        // Amount of Token B desired
) -> Result<()>
```

**Required Accounts**:
| Account | Mutable | Signer | Purpose |
|---------|---------|--------|---------|
| `maker` | No | Yes | Offer creator (must sign transaction) |
| `token_mint_a` | No | No | Token A's mint account |
| `token_mint_b` | No | No | Token B's mint account |
| `maker_token_a_account` | Yes | No | Maker's Token A account |
| `vault` | Yes | No | Token account for storing Token A |
| `offer` | Yes | No | PDA account storing offer details |
| `system_program` | No | No | Solana system program |
| `token_program` | No | No | SPL Token program |
| `associated_token_program` | No | No | Associated Token program |
| `rent` | No | No | Sysvar rent |

**Returns**: `Result<()>` - Success or error

**Errors**:
- Account initialization failures
- Token transfer failures
- Invalid token accounts

**Access Control**: Only the maker can call this instruction (enforced via signer)

---

### Instruction: `take_offer`

Accepts an existing swap offer and completes the atomic exchange.

**Parameters**:
```rust
pub fn take_offer(
    ctx: Context<TakeOffer>,
    id: u64,  // ID of the offer to accept
) -> Result<()>
```

**Required Accounts**:
| Account | Mutable | Signer | Purpose |
|---------|---------|--------|---------|
| `taker` | Yes | Yes | Offer acceptor (must sign) |
| `maker` | Yes | No | Original offer creator |
| `offer` | Yes | No | PDA account with offer details |
| `vault` | Yes | No | Token account holding Token A |
| `token_mint_a` | No | No | Token A's mint |
| `token_mint_b` | No | No | Token B's mint |
| `taker_token_b_account` | Yes | No | Taker's Token B account |
| `maker_token_b_account` | Yes | No | Maker's Token B account |
| `vault_authority_bump` | - | - | PDA bump seed |
| `system_program` | No | No | Solana system program |
| `token_program` | No | No | SPL Token program |
| `associated_token_program` | No | No | Associated Token program |

**Returns**: `Result<()>` - Success or error

**Errors**:
- Offer not found
- Offer already taken (account closed)
- Insufficient taker balance for Token B
- Invalid PDA derivation
- Token transfer failures

**Access Control**: Only the taker can call this instruction (enforcer via signer), but anyone can read the offer details

---

## Project Structure

```
swap/
├── programs/
│   └── swap/
│       ├── src/
│       │   ├── lib.rs                 # Program entry point
│       │   ├── instructions/
│       │   │   ├── mod.rs             # Instruction module definitions
│       │   │   ├── make_offer.rs      # Create offer handler
│       │   │   ├── take_offer.rs      # Accept offer handler
│       │   │   ├── offer.rs           # Offer struct definition
│       │   │   └── shared.rs          # Common utilities
│       │   ├── state/
│       │   │   └── mod.rs             # Account state structures
│       │   ├── constants.rs           # Program constants
│       │   └── error.rs               # Custom errors
│       └── Cargo.toml                 # Rust dependencies
│
├── tests/
│   └── swap.ts                        # TypeScript/Anchor test suite
│
├── migrations/
│   └── deploy.ts                      # Deployment script
│
├── app/                               # Frontend application (optional)
│
├── Anchor.toml                        # Anchor framework config
├── Cargo.toml                         # Workspace config
├── package.json                       # Node.js dependencies
├── tsconfig.json                      # TypeScript configuration
├── rust-toolchain.toml               # Rust version specification
└── README.md                          # This file
```

### Key Files Explained

**lib.rs**: Program entry point that exports the `make_offer` and `take_offer` instructions to the Solana runtime.

**make_offer.rs**: Implements offer creation logic:
- Account validation and initialization
- Token transfer to vault
- Offer metadata storage

**take_offer.rs**: Implements offer acceptance logic:
- Offer validation
- Token swaps (bidirectional)
- Vault cleanup and account closure

**shared.rs**: Contains reusable utilities:
- `transfer_tokens()`: Generic SPL token transfer function with proper error handling

**offer.rs**: Defines the `Offer` struct representing swap terms on-chain.

**constants.rs**: Program-wide constants like the PDA seed.

**error.rs**: Custom error types for improved debugging (extensible for additional error cases).

## Building and Testing

### Build the Program

```bash
# Build in development mode
anchor build

# Build with optimizations for production
anchor build --release
```

Build output:
- Compiled program: `target/deploy/swap.so`
- IDL (Interface Definition Language): `target/idl/swap.json`
- TypeScript types: `target/types/swap.ts`

### Run Tests

```bash
# Run all tests
anchor test

# Run tests with verbose output
anchor test --verbose

# Run specific test file
anchor test -- --grep "specific test name"
```

**Test Prerequisites**:
1. Local Solana validator running (or configure Anchor to use devnet)
2. Test wallet with SOL for transaction fees

**Current Test Structure** (`tests/swap.ts`):
- Framework: Mocha + Chai
- Anchor client for instruction invocation
- Supports both program testing and integration testing

### Build Artifacts

After building, you'll find:

```
target/
├── deploy/
│   ├── swap.so                # Compiled program
│   └── swap-keypair.json      # Program keypair for deployment
├── idl/
│   └── swap.json              # Program IDL
└── types/
    └── swap.ts                # Generated TypeScript types
```

## Deployment

### Prepare for Deployment

1. **Configure Anchor Environment**:
   - Edit `Anchor.toml`
   - Set the cluster (localnet, devnet, testnet, mainnet-beta)
   - Update wallet path
   - Set correct program ID

2. **Example Anchor.toml for Devnet**:
```toml
[provider]
cluster = "devnet"
wallet = "~/.config/solana/id.json"

[programs.devnet]
swap = "YOUR_PROGRAM_ID_HERE"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts"
```

3. **Build the Program**:
```bash
anchor build --release
```

### Deploy to Network

**To Devnet** (for testing):
```bash
anchor deploy --provider.cluster devnet
```

**To Testnet** (staging):
```bash
anchor deploy --provider.cluster testnet
```

**To Mainnet Beta** (production - use with caution):
```bash
anchor deploy --provider.cluster mainnet-beta
```

### Post-Deployment

1. **Verify Program**: Check that the program is deployed:
```bash
solana program show <PROGRAM_ID> --url <CLUSTER>
```

2. **Update IDL**: After deployment, update the on-chain IDL:
```bash
anchor idl init <PROGRAM_ID> --provider.cluster devnet
anchor idl upgrade <PROGRAM_ID> --filepath target/idl/swap.json --provider.cluster devnet
```

3. **Update Frontend**: Use the new program ID and IDL in your frontend application.

## Development Guide

### Adding New Features

To extend the swap protocol:

1. **Create new instruction file** in `programs/swap/src/instructions/`
2. **Define account structure** with Anchor attributes
3. **Implement instruction logic** with proper error handling
4. **Update lib.rs** to export the new instruction
5. **Add tests** in `tests/swap.ts`
6. **Build and test locally** before deploying

### Error Handling

Define custom errors in `error.rs` for better debugging:

```rust
#[error_code]
pub enum CustomError {
    #[msg("Invalid token amount")]
    InvalidAmount,
    #[msg("Offer already taken")]
    OfferAlreadyTaken,
}
```

Use in instructions:
```rust
if amount == 0 {
    return Err(CustomError::InvalidAmount.into());
}
```

### Token Precision

SPL tokens use decimals (1 SOL = 1 billion lamports). When specifying amounts:
- Query the token mint for decimals: `mint.decimals`
- Convert user input: `user_amount * 10^decimals`
- Return to user: `on_chain_amount / 10^decimals`

## Security Considerations

### Implemented Security Measures

✅ **PDA Ownership**: Vaults are controlled by PDAs, not user wallets
✅ **Atomic Execution**: All-or-nothing token swaps
✅ **Authority Verification**: Only authorized signers can trigger transfers
✅ **Account Closure**: Vaults are immediately closed after use
✅ **Input Validation**: Anchor framework validates account constraints

### Security Best Practices

1. **Always Verify Signers**: Ensure critical operations require transaction signatures
2. **Use PDAs for Authority**: Never rely on user-owned accounts for fund custody
3. **Token Account Validation**: Check mint ownership before transfers
4. **Overflow Prevention**: Anchor's types handle overflow protection
5. **Audit Large Deployments**: Have security experts review before mainnet deployment

## Troubleshooting

### Common Issues

**Issue**: "Instruction failed: custom program error: 0x1"
- **Cause**: Account initialization failed or account already exists
- **Solution**: Check that PDA derivation is correct and accounts are properly initialized

**Issue**: "Token amount exceeds vault balance"
- **Cause**: Vault doesn't have enough tokens to fulfill the swap
- **Solution**: Verify the vault was properly funded and tokens weren't transferred elsewhere

**Issue**: "Invalid signer"
- **Cause**: Transaction not signed by required signers
- **Solution**: Ensure taker or maker signs the transaction as appropriate

**Issue**: "ATA doesn't exist"
- **Cause**: Associated Token Account for the recipient hasn't been created
- **Solution**: Create ATA first or use instruction that auto-creates it

## Contributing

To contribute improvements to the swap protocol:

1. Create a feature branch
2. Make your changes and add tests
3. Run `anchor test` to verify
4. Submit a pull request with a clear description

## License

This project is part of the Solana Bootcamp curriculum.

## Resources

- **Anchor Documentation**: https://www.anchor-lang.com
- **Solana Docs**: https://docs.solana.com
- **SPL Token Program**: https://spl.solana.com/token
- **PDA Guide**: https://docs.solana.com/developing/programming-model/calling-between-programs#program-derived-addresses

---

**Last Updated**: November 2024
**Anchor Version**: 0.32.1
**Solana Toolchain**: 1.89.0
