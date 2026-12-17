# Labseal proof

A research sponsor pays a lab for samples and results, but cannot prove which sample produced which result, or stop the same result being sold twice.

Every number below is from real Stellar testnet transactions against the final deployed contract. Nothing here is simulated except where a line says simulation. The cheat panel in the demo app is a labelled browser simulation. The refusals in this table are not. Each refused row is a transaction that was submitted, paid a fee, and was rejected by the contract on-chain, with state unchanged after the full cheat run.

## Contract

- Contract ID: `CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT`
- Explorer: https://stellar.expert/explorer/testnet/contract/CDL5A5PDCLUZ25CGEA5INUCK7EILI4Y26R2BYXETLTGL6AMKC4RWJ7UT
- Network: Stellar testnet, Soroban
- Escrow asset, fixed in the constructor: native XLM Stellar Asset Contract `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
- Sponsor account: `GAWGWLJP4GFYXK6U3DNINVRL2KMDKZRCPIIIFQEKMDPNTR4CWK2U6GND`
- Assigned lab account: `GCZHJEQYYTDAEE7LZPF53WMNBY5CHRFV3FKDZZLACKINGOMAP6ZKZIDL`
- Wrong lab account used for cheat attempts: `GAU5U62IVRZI4UYCETO2TH3MZSQUH7K3VGN7QV2VEFP2WQS6FUVBBIUF`
- WASM hash: `a5eb4aac02a36e74930e2c2074e3e9df508a5f62b9d677983e3d7f8e28ae1061`

## Counts

- Real testnet transactions in this proof: 31 total
- Succeeded: 18
- Cheat or invalid attempts refused on-chain: 13
- Batches created: 3
- Samples committed: 8
- Receipts anchored: 7
- Results sealed and paid: 5
- XLM released to the lab: 9.5 XLM
- XLM refunded to the sponsor, unreleased remainder only: 1 XLM
- Unit tests: 21 passed, 0 failed

Live contract stats read back after the cheat run, unchanged by every refusal: batches 3, samples registered 8, receipts 7, paid 5, released total 95,000,000 stroops, refunded total 10,000,000 stroops. Batch 4 does not exist, so the overfund attempt created nothing.

## How the refusals landed on-chain

Simulating a refused Soroban call returns only the contract error, for example Error(Contract, #15) for a duplicate result, with no footprint and no auth entries. A wallet or SDK that only submits simulated transactions can therefore never record the refusal itself.

`scripts/cheats.mjs` builds the transaction by hand instead: a generous read and write footprint covering the contract instance, batch, sample, result registry and token balance entries, plus a source-account auth entry so `require_auth` passes for the caller and the contract logic is what refuses. The transaction is signed, submitted, pays its fee, and fails in the contract with the error code shown in the table. Diagnostic events in each transaction carry that code.

One discarded attempt is not counted in the 31: an early duplicate-result submission without the auth entry failed with an auth error before reaching contract logic. Hash `2c67209697f40eb25ee4e2ddcc5de878fefaa91569d301b6119082911b2cd757`. It proves nothing about Labseal rules, so it is excluded from the proof table and named here only for honesty.

## Transaction table

| # | What happened | Result | Transaction |
|-|-|-|-|
| 1 | Upload Labseal WASM | Succeeded | [521cde50...716513](https://stellar.expert/explorer/testnet/tx/521cde509fb9e94dd003bd598a87d3c11b32bb367a3a6f8ab2108afef4716513) |
| 2 | Deploy Labseal contract, native XLM escrow asset fixed | Succeeded | [d5400659...14df67](https://stellar.expert/explorer/testnet/tx/d54006596fc4418516eceb58cd6dd3a9732aecbe9834869c6175f0ce6e14df67) |
| 3 | Sponsor escrows 12.5 XLM for 5 committed samples, batch 1 | Succeeded | [cc1a37b5...9f5994](https://stellar.expert/explorer/testnet/tx/cc1a37b5695dde38c689fe947d51a81b6fb4c87af8dfb3b45ef9e12d699f5994) |
| 4 | Assigned lab anchors receipt, sample 1 | Succeeded | [4e510185...1f11d2](https://stellar.expert/explorer/testnet/tx/4e5101854c606642cd53752193afb9bd3608bd1c40525416810bb99ebe1f11d2) |
| 5 | Assigned lab anchors receipt, sample 2 | Succeeded | [aeb6ab47...6dbefd](https://stellar.expert/explorer/testnet/tx/aeb6ab4717674e2a2f1b769d79c6a955884f86dd66be9d15617fed0fbb6dbefd) |
| 6 | Assigned lab anchors receipt, sample 3 | Succeeded | [1e546d7f...0a68d9](https://stellar.expert/explorer/testnet/tx/1e546d7faab84856875cd5e7b301ffbf2a36389529fd08363791f11ed30a68d9) |
| 7 | Assigned lab anchors receipt, sample 4 | Succeeded | [32d34570...39e2ae](https://stellar.expert/explorer/testnet/tx/32d3457081e31e37b8e7a553120e21a276060f4e06ca0100f68ec6a05f39e2ae) |
| 8 | Fresh result sealed and paid 2.5 XLM, sample 1 | Succeeded | [e147d91b...eb0078](https://stellar.expert/explorer/testnet/tx/e147d91b1b74eb0f60accb5cd13688e07859ac8c6aa40066d813023582eb0078) |
| 9 | Fresh result sealed and paid 2.5 XLM, sample 2 | Succeeded | [5d51e0f3...8d5d39](https://stellar.expert/explorer/testnet/tx/5d51e0f3c2d63f9bf424deddf8425c6eaac8bcea077a19336f3c484d428d5d39) |
| 10 | Fresh result sealed and paid 2.5 XLM, sample 3 | Succeeded | [fc9bd6d9...0085b3](https://stellar.expert/explorer/testnet/tx/fc9bd6d90bc345a59e205c4506d48b0a9b66326df27649567a0a4565da0085b3) |
| 11 | Sponsor escrows 2 XLM for 2 samples, batch 2, short deadline | Succeeded | [483c8b60...87e19b](https://stellar.expert/explorer/testnet/tx/483c8b605a8e66e2a0fb366204de4971e6f44dc4d26d1688a105d2ff3187e19b) |
| 12 | Assigned lab anchors receipt, batch 2 sample 1 | Succeeded | [31a3fdb9...5c36ed](https://stellar.expert/explorer/testnet/tx/31a3fdb95b48be050df3cd570126990a4ae59a067c5b1d8a9bff5263f55c36ed) |
| 13 | Assigned lab anchors receipt, batch 2 sample 2 | Succeeded | [ba8dd492...dde05e](https://stellar.expert/explorer/testnet/tx/ba8dd492748f24f55fc65495d36f72197640f19034ccddf37e1ff61eefdde05e) |
| 14 | Fresh result sealed and paid 1 XLM, batch 2 sample 1 | Succeeded | [26ccc311...68365b](https://stellar.expert/explorer/testnet/tx/26ccc31174b5766064d68ca88a8d74d9f4e2af019c2ded3bbd9ed34a5268365b) |
| 15 | Sponsor refunds unreleased 1 XLM remainder, batch 2 | Succeeded | [0b0c4236...a21e83](https://stellar.expert/explorer/testnet/tx/0b0c42365bc648daf325e3473242eac33a55c112cc8bd4d58beb367efda21e83) |
| 16 | Sponsor escrows 1 XLM for 1 sample, batch 3 | Succeeded | [554bc8c5...c4c3f7](https://stellar.expert/explorer/testnet/tx/554bc8c51023fd9ca8a4f1063e76ffb5fdee3081aece5fefbafe257e11c4c3f7) |
| 17 | Assigned lab anchors receipt, batch 3 sample 1 | Succeeded | [97b7e3e3...cfccfe](https://stellar.expert/explorer/testnet/tx/97b7e3e3695034506186d6a284d1175dfdd64dbad8d9924af690809874cfccfe) |
| 18 | Fresh result sealed and paid 1 XLM, batch 3 sample 1 | Succeeded | [fe5c4eef...8a4b24](https://stellar.expert/explorer/testnet/tx/fe5c4eefb2d1073f5e8b71b49c1c65d41bb3209855e5001ed276d826348a4b24) |
| 19 | Cheat: same result resold against sample 4 | Refused on-chain (DuplicateResult, code 15) | [86b77965...b03b07](https://stellar.expert/explorer/testnet/tx/86b7796514ff6a8ae978c6124e6ea40e2ce7d80205d448a38e339b4a87b03b07) |
| 20 | Cheat: result before any receipt, sample 5 | Refused on-chain (UnreceivedSample, code 13) | [55d82522...d257d3](https://stellar.expert/explorer/testnet/tx/55d8252279ec3674193b2547cded3c458b98b402582314608b633e5c9cd257d3) |
| 21 | Cheat: wrong lab anchors receipt, sample 5 | Refused on-chain (WrongLab, code 9) | [01f5cace...d39814](https://stellar.expert/explorer/testnet/tx/01f5cacec56cddf891618520c257261beb754de7036672b4463dbd04f8d39814) |
| 22 | Cheat: wrong lab submits result, sample 4 | Refused on-chain (WrongLab, code 9) | [ff64071f...855a0d](https://stellar.expert/explorer/testnet/tx/ff64071f5c421d6cd3582f51e69a252bde1ee7988e2ef0c9dfcfdedc52855a0d) |
| 23 | Cheat: second receipt for sample 4 | Refused on-chain (AlreadyReceived, code 12) | [8aef3f4a...75a79c](https://stellar.expert/explorer/testnet/tx/8aef3f4a27a2d5ddc356d5a6c1ae88bf120f9a3302df9424c557e44a4975a79c) |
| 24 | Cheat: double payment for sample 1 with a fresh hash | Refused on-chain (AlreadyPaid, code 14) | [983a3be4...a0ce6e](https://stellar.expert/explorer/testnet/tx/983a3be420118bf41518d78a214b5b454f7947d20b8e8f9f4e008a021fa0ce6e) |
| 25 | Cheat: invented sixth sample, over the committed cap | Refused on-chain (SampleNotFound, code 8) | [b0f0cdbe...365947](https://stellar.expert/explorer/testnet/tx/b0f0cdbed2a227eba70bf6ce0cee796d6b28edbf7aa62e5461af41548d365947) |
| 26 | Cheat: sponsor refunds batch 1 before the deadline | Refused on-chain (EarlyRefund, code 17) | [fc6bcc9a...ce3dad](https://stellar.expert/explorer/testnet/tx/fc6bcc9abf44c83332878152af9cd5970c4e8facf50e457723f0097a9cce3dad) |
| 27 | Cheat: lab tries to refund batch 1 to itself | Refused on-chain (WrongSponsor, code 10) | [720dd640...cb08e9](https://stellar.expert/explorer/testnet/tx/720dd64001f4484fa2d88882ea2ff99cb7ce63c8c8317ee1bac4e1020bcb08e9) |
| 28 | Cheat: batch 3 result resold in batch 1, sample 4 | Refused on-chain (DuplicateResult, code 15) | [e30bddc4...399ad7](https://stellar.expert/explorer/testnet/tx/e30bddc4fa124a235e4c334b2ad0bc3d8135f1a5da3c5e2aeffb6a9db2399ad7) |
| 29 | Cheat: late result after batch 2 deadline, sample 2 | Refused on-chain (BatchExpired, code 11) | [22b800b4...a2aaf6](https://stellar.expert/explorer/testnet/tx/22b800b443d290926981c296fca6ff15cd4bbd8f3cecf24458405f1ae3a2aaf6) |
| 30 | Cheat: second refund of batch 2 | Refused on-chain (NothingToRefund, code 18) | [8279464b...456734](https://stellar.expert/explorer/testnet/tx/8279464bc5eb0589a9bf39492276c63a3ba045d6c23e91fde59d3fe0a9456734) |
| 31 | Cheat: batch needing 20,000 XLM the sponsor does not hold | Refused on-chain (InsufficientBalance (native XLM token contract)) | [470c6db5...b31f8f](https://stellar.expert/explorer/testnet/tx/470c6db5aa1967e4523d1567c4d9776c6f659c97763618e2ce98b1c369b31f8f) |

## What each cheat proved

- Duplicate result, same batch and across batches: refused with DuplicateResult, code 15. A paid result hash is burned globally.
- Result before receipt: refused with UnreceivedSample, code 13.
- Wrong lab receipt and wrong lab result: refused with WrongLab, code 9.
- Second receipt: refused with AlreadyReceived, code 12.
- Double payment with a fresh hash: refused with AlreadyPaid, code 14.
- Invented sample over the committed cap: refused with SampleNotFound, code 8. A fourth or sixth paid sample cannot be invented because the sponsor committed the exact set.
- Early refund: refused with EarlyRefund, code 17. The lab window cannot be cut short.
- Lab refunding to itself: refused with WrongSponsor, code 10.
- Late result after the deadline: refused with BatchExpired, code 11.
- Second refund: refused with NothingToRefund, code 18.
- Overfund batch needing 20,000 XLM the sponsor does not hold: refused by the native XLM token contract for insufficient balance, and the whole creation rolled back. No unfunded batch exists.

## Audit pass

The contract was re-read adversarially before this proof was finalised. Checks covered overflow, trapped coins, late payment, refund accounting, hash injection, state before sends, deadline edges and auth.

- Overflow: price is capped, escrow total uses checked multiplication, release total uses checked addition, and the release profile keeps overflow checks on. A 100 sample batch at the maximum sample count escrows in full in unit tests.
- Deadline edge: receipt and result at the deadline second still land, refund at the deadline second is still early, one second later lab work is refused and refund opens. There is no overlap window where lab payment and sponsor refund can take the same coin. Covered by the deadline boundary unit test.
- Refund accounting: across two partial batches, released plus refunded equals total escrow exactly, nothing trapped and nothing invented. Covered by the cross-batch accounting unit test.
- Auth: sponsor authorizes creation and refund, assigned lab authorizes receipt and result. Passing another address without its signature fails at require_auth before contract logic, as the discarded attempt above showed.
- Hash injection: sample, receipt and result hashes are fixed 32 byte values in the contract interface, and zero hashes are refused for all three.
- State before sends: sample state, result-used mark, released total and refunded total are written before any token transfer out. A failed transfer rolls the whole transaction back, which the overfund refusal demonstrates for creation.

No contract flaw requiring a redeploy was found in this pass, so the proof above runs against the originally deployed contract and the final contract are the same. Three boundary tests were added during the audit, taking the suite from 18 to 21 tests. Test code changes do not change the deployed WASM.

## Honest limits

- The contract proves uniqueness, binding, order and payment. It cannot prove the science is true. A lab can still submit a fresh hash of a wrong result.
- Receipt hashes are anchored per sample but are not required to be unique. The binding that matters is sample hash to receipt to result, in order, by the assigned lab.
- Global result uniqueness is first come. If a result hash leaks before the assigned lab submits it, another lab in another batch could burn it first and block the original payment. Keeping result hashes private until submission is an operational requirement.
- XLM sent directly to the contract address outside `create_batch` is not accounted to any batch and cannot be swept out. There is no admin or sweep function by design.
- Persistent entries carry a time to live and are extended on use. An entry untouched for a long period can be archived by the network and must be restored, at rent cost, before use. Archived is not deleted, and uniqueness survives restore, but long-lived batches should expect restore fees.
- The escrow asset is fixed at deploy time and is public in the constructor. A deployment naming a fake token would only escrow that fake token. This deployment names the native XLM asset contract, linked above.
- This is testnet XLM with no real value. No patient or sample data is on-chain in this proof, only hashes of labelled test strings.
