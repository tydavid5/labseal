# Labseal invariants

Problem: A research sponsor pays a lab for samples and results, but cannot prove which sample produced which result, or stop the same result being sold twice.

Written before the contract code. Every invariant has a unit test, and the key ones also have a real Stellar testnet transaction in PROOF.md.

## Money

1. Escrow backing. A batch exists only after the sponsor transfers price times sample count into the contract in the same transaction. No unfunded batch can be created.
2. Fixed asset. The escrow token is set once in the constructor. No batch can switch the asset.
3. Release cap. Total released for a batch never exceeds escrow total for that batch. Each release is exactly the batch price.
4. Paid once. A sample moves Registered to Received to Paid, in that order only. A Paid sample can never be paid again.
5. Refund safety. Only the sponsor can refund, only after the deadline, and only escrow total minus released minus already refunded. Released funds are never touched by a refund. A second refund finds nothing and is refused.
6. Bounds. Price must be positive and under a hard cap. Sample count is between 1 and 100. Total escrow uses checked multiplication. Amounts never overflow silently.

## Binding and uniqueness

7. Committed sample set. The sponsor commits the exact sample hashes at batch creation. A sample that was not committed cannot be receipted or paid. Duplicate sample hashes inside one batch are refused.
8. Receipt before result. A result can only be submitted for a sample in Received state. Result before receipt is refused.
9. Global result uniqueness. A result hash can be paid once across all batches, forever. The same result submitted for a second sample, or in a second batch, is refused.
10. Assigned lab only. Only the lab named at batch creation can anchor receipts or submit results for that batch. The sponsor cannot receipt or result its own batch, and lab must differ from sponsor at creation.
11. Non-zero hashes. Sample, receipt and result hashes must be non-zero, so an empty placeholder cannot be sealed.

## Time

12. Deadline window. Deadline must be in the future and at most one year out at creation.
13. No late work. Receipts and results after the deadline are refused.
14. No early refund. Refund at or before the deadline is refused, so the lab window cannot be cut short by the sponsor.

## Ordering

15. State before sends. Sample state, result-used mark, released total and refunded total are all written before any token transfer out of the contract. If a transfer fails, the whole transaction rolls back.
16. Auth on every move. Sponsor authorizes creation and refund. Lab authorizes receipt and result. Views need no auth and move nothing.

## Honest limit

The contract proves uniqueness, binding, order and payment. It cannot prove the science is true. A lab can still submit a fresh hash of a wrong result. What Labseal removes is double selling, sample swapping after commitment, and payment without a receipt trail. Scientific validity still needs review, replication and audit, off-chain.
