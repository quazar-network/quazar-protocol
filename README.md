# Quazar Protocol

**Quazar Protocol** is a next-generation Layer 1 blockchain optimized for efficient GPU mining and fully compatible with the Ethereum Virtual Machine (EVM).

> [!IMPORTANT]
> **Status: In Development**
> This project is currently in early active development. The code is not yet production-ready.
> **There is NO active testnet yet.**
> Please beware of scams. Follow official announcements ONLY on our website.

The project aims to combines a high-performance EVM-compatible ledger with a **Decentralized Physical Infrastructure Network (DePIN)** for AI inference and training.

## Core Pillars

-   **AI-Driven Consensus**: GPUs earn rewards by performing useful AI tasks (LLM Inference, ML Training) instead of random hashing.
-   **EVM Compatibility**: Built on `revm`, offering full support for Ethereum smart contracts to manage compute jobs, payments, and DAOs.
-   **High Performance**: Native Rust implementation with parallel execution, powered by the MDBX database for maximal throughput.
-   **Decentralized Orchestration**: The blockchain serves as the trustless coordinator for the global market of GPU power.

---

## Community & Updates

For the latest news, testnet announcements, and community channels (Discord, Twitter/X, Telegram), please visit our official website:

👉 **[https://quazar.io](https://quazar.io)**

---

## Compute Provider Instructions (Miners)

Turn your GPU into a worker node to process AI jobs and earn rewards.

### Requirements
-   OS: Linux / macOS / Windows
-   Rust (latest stable version)
-   GPU (NVIDIA/AMD/Apple Silicon) — *Required for AI jobs*

### Running the Node

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/quazar-protocol/quazar-protocol.git
    cd quazar-protocol
    ```

2.  **Run the node in release mode:**
    ```bash
    cargo run --release -p node
    ```

    *The node will initialize, detect your GPU capabilities, and register as a compute provider on the network.*

3.  **Logs:**
    Monitor output for job assignments:
    `INFO compute: GPU Detected: "NVIDIA RTX 4090"`
    `INFO consensus: Produced Block #...`

---

## Developer Instructions

### Building from Source

1.  Install Rust:
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

2.  Build the project:
    ```bash
    cargo build
    ```

3.  Run tests and checks:
    ```bash
    cargo check
    cargo test
    ```

### Project Structure

-   `crates/node`: Main entry point.
-   `crates/core`: Blockchain primitives.
-   `crates/consensus`: Consensus logic.
-   `crates/execution`: EVM execution layer.
-   `crates/compute`: AI/GPU workload management.
-   `crates/storage`: Persistent state (MDBX).
-   `crates/network`: P2P communication.
