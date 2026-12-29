# Labseal

A sponsor pays a lab to test samples and send back results. But they cannot be sure which sample each result came from, and nothing stops the lab selling the same result to someone else too.

Labseal seals that gap on Stellar. A sponsor escrows XLM in a Soroban contract for a committed set of sample hashes and names one assigned lab. The lab anchors a receipt hash when each sample arrives, then submits a result hash bound to that sample. The contract releases the batch price per fresh result only. A duplicate result hash, the wrong lab, an unreceived sample, an invented sample, or a second payment is refused on-chain. No patient or sample data goes on-chain, only hashes.

Pays only for a fresh result.

## Start here

| What | Where |
|-|-|
| Live demo | https://labseal-beryl.vercel.app/ , judge path below, no wallet and no signup |
| Contract on Stellar testnet | `CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT` |
| Contract explorer | https://stellar.expert/explorer/testnet/contract/CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT |
| Proof, 31 real testnet transactions | `docs/PROOF.md` |
| Invariants written before the code | `docs/INVARIANTS.md` |
| Contract source | `contracts/labseal/src/lib.rs` |
| Unit tests, 21 passed | `contracts/labseal/src/test.rs` |
| Proof runner | `scripts/proof.mjs` |
| Cheat refusal runner | `scripts/cheats.mjs` |

## Judge path, five minutes, no wallet

1. Open the demo. The first screen states the problem and reads live state from the deployed contract on Stellar testnet: 12.5 XLM escrowed in batch 1, 5 results sealed and paid, 7 receipts anchored, 13 cheat attempts refused on-chain.
2. Scroll to the cheat test. That panel is a labelled browser simulation mirroring the contract rules. Anchor a receipt, submit a fresh result, then try reselling result 1 and acting as the wrong lab. Both cheats are refused in the panel.
3. Scroll to the proof table. Every row is a real testnet transaction with an explorer link, including the 13 refusals. The duplicate result refusal carries contract error 15, DuplicateResult, in its diagnostic events.
4. Read the honest limit at the bottom of the demo and in `docs/PROOF.md`.

## Proof numbers

- 31 real Stellar testnet transactions: 18 succeeded, 13 cheat or invalid attempts refused on-chain
- 3 batches, 8 samples committed, 7 receipts anchored, 5 results sealed and paid
- 9.5 XLM released to the lab, 1 XLM refunded to the sponsor as unreleased remainder only
- 21 unit tests passed, 0 failed, covering every invariant in `docs/INVARIANTS.md`
- Live stats read back after the cheat run were unchanged by every refusal

Full table with explorer links, error codes, audit notes and limits: `docs/PROOF.md`.

## How it works

1. Sponsor commits and escrows. `create_batch` names one lab, commits the exact sample hash set, and transfers price times sample count into the contract in the same transaction. An unfunded batch cannot exist, a duplicate or zero sample hash refuses the whole batch, and lab must differ from sponsor.
2. Lab anchors receipt. `anchor_receipt` can only be called by the assigned lab, only for a committed sample, only before the deadline, and only once per sample.
3. Fresh result gets paid. `submit_result` can only be called by the assigned lab for a received sample. If the result hash is globally fresh, the sample is marked paid, the hash is burned in a global registry, and the batch price is released to the lab in the same transaction. If the hash was paid before, in any batch, the call is refused with DuplicateResult.
4. Sponsor refunds the remainder. `refund` can only be called by the sponsor, only after the deadline, and only pays escrow total minus released minus already refunded. Released payment for sealed results is never touched.

Architecture is deliberately small: one Soroban contract, one fixed escrow asset set in the constructor (native XLM on this deployment), persistent storage for batches, samples and the global result registry, and events for batch creation, receipt, payment and refund. The demo app is static HTML and JavaScript with a read-only testnet simulation for live numbers and a recorded proof fallback that says so if the live read fails.

## Why Stellar

Escrow, binding and payment need to be one atomic move. Soroban holds the XLM, checks the receipt trail and the global result registry, and pays the lab in the same transaction that seals the result. Remove Stellar and the rule is just a promise in a database, kept by whoever runs that database.

## Run it

Unit tests:

```sh
cargo test
```

Expected: 21 passed, 0 failed.

Demo app, any static server from the repo root:

```sh
cd app && python3 -m http.server 8000
```

Then open http://localhost:8000 in a browser. Live numbers read from Stellar testnet with no wallet. If that read fails, recorded proof numbers show and the badge says so.

Build the contract WASM:

```sh
stellar contract build
```

Replay the testnet proof on a fresh deployment. Keys are read from environment variables only and are never printed or committed. The Stellar CLI identity store lives outside this repo.

```sh
LABSEAL_SPONSOR_SECRET=... LABSEAL_LAB_SECRET=... LABSEAL_WRONGLAB_SECRET=... node scripts/proof.mjs
LABSEAL_SPONSOR_SECRET=... LABSEAL_LAB_SECRET=... LABSEAL_WRONGLAB_SECRET=... node scripts/cheats.mjs
```

`scripts/proof.mjs` deploys a new contract and runs the happy path. `scripts/cheats.mjs` then submits the 13 cheat attempts as real transactions with hand-built footprints and auth entries, because simulating a refused call returns no footprint to submit. Both scripts rewrite `app/proof.json`. Do not run them against the recorded proof unless a fresh deployment is intended.

## Honest limits

The contract proves uniqueness, binding, order and payment. It cannot prove the science is true. A lab can still submit a fresh hash of a wrong result. What Labseal removes is double selling, sample swapping after commitment, and payment without a receipt trail. Scientific validity still needs review, replication and audit, off-chain.

More limits, including result hash front-running, direct transfers to the contract address, and entry time to live and restore fees, are listed in `docs/PROOF.md`. This deployment runs on testnet XLM with no real value.

## Builder

Taiwo John, solo, Lagos, Nigeria. MSc Immunology, University of Ibadan. The sample and result binding problem is from lab work, not from a category list.

Built for Stellar Hacks: Full Orbit. Submission deadline Dec 29, 2026, 21:00 WAT.
