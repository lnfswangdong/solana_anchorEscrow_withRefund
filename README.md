# Blueshift Anchor Escrow

A Solana escrow program built with Anchor framework for trustless token swaps.

## Overview

This program enables peer-to-peer token exchanges without requiring trust between parties. A maker creates an escrow offer by depositing tokens, and a taker can fulfill the swap by providing the requested tokens.

## Instructions

| Instruction | Description |
|-------------|-------------|
| `make` | Create an escrow offer by depositing token A into a vault |
| `take` | Accept an escrow offer by swapping token B for token A |
| `refund` | Cancel an escrow and reclaim deposited tokens |

## How It Works

1. **Maker** calls `make` with:
   - `seed`: Unique identifier for the escrow PDA
   - `amount`: Amount of token A to deposit
   - `receive`: Amount of token B expected in return

2. **Taker** calls `take` to complete the swap:
   - Sends `receive` amount of token B to maker
   - Receives `amount` of token A from vault

3. **Refund** (optional): Maker can cancel and reclaim tokens if no taker has accepted

## Build

```bash
anchor build
```

## Test

```bash
anchor test
```

## Program ID

```
22222222222222222222222222222222222222222222
```

## License

MIT
