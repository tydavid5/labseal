# Labseal submission draft

Status: v3 look approved by 5 on Dec 17 2026, demo deployed and live click tested. Not submitted. Video made for private approval, no public upload yet. Do not submit before 5 approves the exact demo video.

## Name

Labseal

## Tagline

Paid only for a fresh result.

## Problem

A research sponsor pays a lab for samples and results, but cannot prove which sample produced which result, or stop the same result being sold twice.

## How it works

Labseal escrows XLM in a Soroban contract for a committed set of sample hashes and names one assigned lab. The lab anchors a receipt hash when each sample arrives, then submits a result hash bound to that sample. The contract releases the batch price per fresh result only.

Duplicate result hashes are refused globally, across every batch. The wrong lab cannot receipt or result a batch. A result before a receipt is refused. A sample that was not committed by the sponsor cannot be invented. A paid sample cannot be paid again. The sponsor can refund only the unreleased remainder, only after the deadline.

No patient or sample data goes on-chain, only hashes.

## Links

- Live demo: https://labseal-beryl.vercel.app/
- Repo: https://github.com/tydavid5/labseal (creation pending, GitHub integration returned 403 on create, browser route needed)
- Demo video: link after 5 private approval and upload

## Proof

- Contract: CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT
- Contract explorer: https://stellar.expert/explorer/testnet/contract/CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT
- Testnet transactions: 31 total, 18 succeeded, 13 cheat or invalid attempts refused on-chain
- Batches: 3, samples committed: 8, receipts anchored: 7
- Results sealed and paid: 5, releasing 9.5 XLM to the lab
- Refunded to sponsor, unreleased remainder only: 1 XLM
- Duplicate result refusal: contract error 15, DuplicateResult, in the diagnostic events of the refused transactions
- Unit tests: 21 passed, 0 failed, covering every invariant in docs/INVARIANTS.md
- Full proof table: docs/PROOF.md
- Judge path: open the demo, no wallet, no signup. Live testnet state first, labelled simulated cheat test second, real proof table third.

Refused simulations return no footprint on Soroban, so the 13 refusals were submitted as real transactions with hand-built footprints and auth entries. Each one paid a fee, failed in the contract with the error code recorded in docs/PROOF.md, and left state unchanged. Live stats read back after the cheat run match the numbers above.

## Honest limit

The contract proves uniqueness, binding, order and payment. It cannot prove the science is true. A lab can still submit a fresh hash of a wrong result. What Labseal removes is double selling, sample swapping after commitment, and payment without a receipt trail. Scientific validity still needs review, replication and audit, off-chain.

This deployment runs on testnet XLM with no real value.

## Why Stellar

Escrow, binding and payment need to be one atomic move. Soroban holds the XLM, checks the receipt trail and the global result registry, and pays the lab in the same transaction that seals the result. Remove Stellar and the guardrail is just a database promise.

## Builder

Taiwo John, solo, Lagos, Nigeria. MSc Immunology, University of Ibadan. The sample and result binding problem is from lab work, not from a category list.

## Still needed before submission

- 5 private approval of the exact demo video file, then upload
- Repo created at tydavid5/labseal, pushed and links checked back live
- DoraHacks form read live, every required field answered from the numbers above
- Deadline: Dec 29, 2026, 21:00 WAT
