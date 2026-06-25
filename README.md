# SCAN BOT

## Project Overview

SCAN BOT is a Rust-based async crawler designed to scan X (formerly Twitter) for emerging crypto projects. It filters profiles to find high-potential projects with fewer than 500 followers and extracts key contact information including Name, Email, DM Status, Website, Telegram, and Discord links.

This project is built in **Rust** to ensure high performance, memory safety, and seamless future integration with the Solana blockchain ecosystem.

## Getting Started

### Prerequisites
- [Rust & Cargo](https://rustup.rs/)

### Setup
1. Clone or download this repository.
2. Create a `.env` file in the root directory.
3. Add your X authentication cookies to the `.env` file. These are required as we use a custom HTTP client approach (`reqwest`) to interact with X's internal GraphQL endpoints without official API keys:
   ```env
   AUTH_TOKEN=your_auth_token_here
   CT0=your_ct0_csrf_token_here
   ```

### Running the Bot
Compile and run the project using Cargo:
```bash
cargo run
```

### Testing
We follow strict Test-Driven Development (TDD) protocols. To run the test suite:
```bash
cargo test
```

## Documentation

- `README.md`: General project overview and setup instructions.
- `AGENT.md`: Operational guidelines for AI agents assisting with this repository.
- `TDD.md`: Test-Driven Development protocols and testing conventions.
