# Anchor Counter Lab

A small Solana program in Rust. Each signer gets a counter at a program-derived address (PDA). This first lab follows one instruction from a client's encoded request to the bytes written into the account.

## How it works

| Instruction | Accounts | Result |
| --- | --- | --- |
| `initialize` | Signer funding account creation, counter PDA, System Program | Creates the counter with value `0`. |
| `increment` | Signer, writable counter PDA | Adds one. At `u64::MAX` it returns `Overflow` and preserves the value. |

The PDA seeds are the bytes `b"counter"` and the signer's public key. Anchor checks the derived address on each increment, so the account only needs to store the eight-byte value and its Anchor discriminator. See the [program](programs/counter-lab/src/lib.rs).

## Run locally

Install Rust and Cargo to run the tests. For the SBF build, install Solana CLI and Anchor CLI as well. The development environment used Rust 1.100.1, Solana CLI 4.1.2 and Anchor 1.2.2. [Installation guide](https://www.anchor-lang.com/docs/installation)

```sh
cargo test --locked
anchor build --ignore-keys
```

The build writes the Solana executable to `target/deploy/counter_lab.so` and the client interface to `target/idl/counter_lab.json`. A fresh checkout generates its own local build keypair. The build-only flag preserves the example program ID. Both commands run locally without a funded wallet.

## What the tests cover

Three unit tests check successive increments, the transition from `u64::MAX - 1` through overflow, and the serialized size allocated by `initialize`.

The [native instruction test](programs/counter-lab/tests/dispatch.rs) prepares the account bytes for `41`, encodes `increment`, calls the Anchor entrypoint, and reads back `42`. It exercises account validation and serialization on the host. Creating the PDA through the System Program and executing the compiled SBF binary in a validator are outside this first test suite.

## Reproduce the counter checkpoint

From the repository root, run just the [native instruction test](programs/counter-lab/tests/dispatch.rs):

```sh
cargo test --locked -p counter-lab --test dispatch -- --show-output
```

The test starts with 41 in the serialized account, sends an encoded increment through the program entrypoint, and asserts that the account now contains 42. The test prints the instruction bytes and both account snapshots. [Step through this recording in Vault Replay](https://dreddxyz.github.io/secure-vault/#anchor-counter/1).

For a Solidity example, open the [Vault Replay midpoint checkpoint](https://dreddxyz.github.io/secure-vault/#midpoint/4). Advance one step to see the two payout schedules diverge, then export that step as a Foundry test. [Portfolio](https://dreddxyz.github.io/#work)
