# Solana Assembly Memo Challenge

A Solana program written in sBPF assembly that implements a memo program capable of logging arbitrary instruction data. This program demonstrates low-level Solana program development using pure assembly language.

## Overview

This program implements a minimal Solana program that:
- Rejects any instructions containing accounts (fails if account count > 0)
- Dynamically reads instruction data of any length
- Logs the instruction data using Solana's logging syscall
- Works with any input string without hardcoding

## Challenge Requirements

The program was built to meet the following requirements:

1. **Single Instruction Handler**: The program handles one instruction type
2. **Account Validation**: Must fail if the instruction contains any accounts
3. **Dynamic Data Logging**: Must log instruction data dynamically (not hardcoded)
4. **Syscall Integration**: Uses `sol_log_` syscall to output data

## Implementation Details

### Assembly Program Structure

The program is implemented in `src/assembly-memo-challenge/assembly-memo-challenge.s`:

```assembly
.globl entrypoint
entrypoint:
  ldxdw r0, [r1 + 0x00]   ; load number of accounts → r0 (fail if > 0)
  ldxdw r2, [r1 + 0x08]   ; load instruction data length → r2
  add64 r1, 0x10          ; point r1 to instruction data
  call sol_log_           ; sol_log_ syscall
  exit
```

### How It Works

1. **Account Validation**: The program loads the number of accounts from `[r1 + 0x00]` into register `r0`. Since `r0` is the return register, if accounts > 0, the program automatically fails.

2. **Data Length**: The instruction data length is loaded from `[r1 + 0x08]` into register `r2`, which is required by the `sol_log_` syscall.

3. **Data Pointer**: The register `r1` is adjusted by 0x10 bytes to point to the actual instruction data bytes (skipping the 16-byte header containing account count and data length).

4. **Logging**: The `sol_log_` syscall is invoked with:
   - `r1`: Pointer to instruction data
   - `r2`: Length of instruction data

5. **Exit**: The program exits, returning the account count in `r0` (0 for success).

### Memory Layout

When Solana calls the program, register `r1` points to a structure:

```
r1 → +0x00  u64  number_of_accounts
     +0x08  u64  instruction_data_length
     +0x10  u8[] instruction_data_bytes
```

## Building

This project uses the [sbpf](https://github.com/blueshift-gg/sbpf) toolchain for building Solana assembly programs.

### Prerequisites

- Rust toolchain
- sBPF package installed via cargo

### Build Command

```bash
sbpf build
```

This generates a `.so` file in the `target/deploy/` directory (or `deploy/` directory depending on configuration).

## Testing

The project includes Rust-based tests using the `mollusk-svm` simulator. The tests verify:

1. **Challenge 1**: Program succeeds and logs "Hello, Solana!"
2. **Challenge 2**: Program succeeds and logs "Hello, Solana, but different!" (verifying dynamic behavior)

Run tests with:

```bash
cargo test --features test-sbf
```

## Project Structure

```
assembly-memo-challenge/
├── Cargo.toml
├── README.md
├── src/
│   ├── assembly-memo-challenge/
│   │   └── assembly-memo-challenge.s  # Main assembly program
│   └── lib.rs                         # Test suite
├── deploy/
│   ├── assembly-memo-challenge-keypair.json
│   └── assembly-memo-challenge.so     # Compiled program
└── .gitignore
```

## Key Learnings

This challenge demonstrates:

1. **Low-level Solana Programming**: Working directly with sBPF assembly and understanding the runtime's memory layout
2. **Syscall Usage**: Proper invocation of Solana's built-in syscalls (`sol_log_`)
3. **Register Management**: Understanding how Solana uses registers (r0 for return value, r1 for input pointer, r2 for length)
4. **Dynamic Data Handling**: Reading and processing variable-length instruction data without hardcoding
5. **Error Handling**: Using return register semantics to fail programs when invalid conditions are met

## References

- [Solana Program Library - Memo](https://spl.solana.com/memo)
- [sBPF Toolchain](https://github.com/blueshift-gg/sbpf)
- Solana Assembly Course - Introduction to Assembly

## License

This project is part of the Solana Proof of Skill Challenge.
