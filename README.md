
# RWA Tokenizer — Full Starter Project

This archive contains a starter for a Real-World Asset (RWA) tokenization platform:
- Anchor (Solana) program (programs/rwa-tokenizer)
- Next.js frontend (frontend-nextjs)
- Minimal Rails compliance microservice (rails-compliance-service)

**Important:** This is a developer starter. Do NOT deploy to production/mainnet without finishing security-critical TODOs (ed25519 verification replay protection, message format checks, nonce storage, KYC data handling, audits).

## Quick local run notes

### Solana/Anchor program
- Install Solana toolchain and Anchor (https://project-serum.github.io/anchor/)
- Start local validator: `solana-test-validator --reset`
- Build & test: `anchor test` (run from repo root that contains Anchor.toml)

### Next.js frontend
- cd frontend-nextjs
- npm install
- npm run dev
- Open http://localhost:3000

### Rails compliance service (demo)
- cd rails-compliance-service
- bundle install
- rails server -p 4000
- POST to http://localhost:4000/verify with JSON { "investor_pubkey": "..." }

