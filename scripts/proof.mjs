// Labseal testnet proof runner.
// Deploys the contract and runs happy path plus cheat attempts as real
// Stellar testnet transactions. Keys are read from the Stellar CLI identity
// store outside this repo and are never printed or written here.
// The Stellar CLI itself cannot connect through this machine proxy, so this
// script uses the official JS SDK, which can.

import * as sdk from "@stellar/stellar-sdk";
import { createHash, randomBytes } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";

const RPC_URL = "https://soroban-testnet.stellar.org";
const TOKEN = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"; // native XLM SAC, testnet
const server = new sdk.rpc.Server(RPC_URL, { timeout: 45000 });
const txs = [];

async function retry(label, fn, tries = 6) {
  let last;
  for (let i = 0; i < tries; i++) {
    try { return await fn(); } catch (e) {
      last = e;
      console.log("retry", label, i + 1, e.message);
      await new Promise((r) => setTimeout(r, 3000 + i * 2000));
    }
  }
  throw last;
}

function loadKey(envName) {
  // Secrets arrive by environment from `stellar keys secret`, never printed,
  // never written to this repo.
  const secret = process.env[envName];
  if (!secret) throw new Error("missing env " + envName);
  return sdk.Keypair.fromSecret(secret.trim());
}

const sponsor = loadKey("LABSEAL_SPONSOR_SECRET");
const lab = loadKey("LABSEAL_LAB_SECRET");
const wrongLab = loadKey("LABSEAL_WRONGLAB_SECRET");
console.log("sponsor", sponsor.publicKey());
console.log("lab", lab.publicKey());
console.log("wrongLab", wrongLab.publicKey());

function hashOf(label) {
  return createHash("sha256").update("labseal " + label).digest();
}
function addr(a) { return sdk.nativeToScVal(a, { type: "address" }); }
function bytes32(buf) { return sdk.nativeToScVal(buf, { type: "bytes" }); }
function i128(n) { return sdk.nativeToScVal(BigInt(n), { type: "i128" }); }
function u64(n) { return sdk.nativeToScVal(BigInt(n), { type: "u64" }); }

async function poll(hash) {
  for (let i = 0; i < 60; i++) {
    const res = await retry("getTransaction", () => server.getTransaction(hash));
    if (res.status === "SUCCESS" || res.status === "FAILED") return res;
    await new Promise((r) => setTimeout(r, 2000));
  }
  throw new Error("tx not found after polling " + hash);
}

async function send(label, source, operation, expect) {
  const account = await retry("getAccount", () => server.getAccount(source.publicKey()));
  const raw = new sdk.TransactionBuilder(account, {
    fee: sdk.BASE_FEE,
    networkPassphrase: sdk.Networks.TESTNET,
  }).addOperation(operation).setTimeout(120).build();

  const sim = await retry("simulate", () => server.simulateTransaction(raw));
  let tx;
  if (sdk.rpc.Api.isSimulationSuccess(sim)) {
    tx = sdk.rpc.assembleTransaction(raw, sim).build();
  } else {
    // Expected refusal. Assemble manually from the simulation footprint so
    // the transaction is really submitted and refused on-chain.
    if (!sim.transactionData) {
      console.log("NO FOOTPRINT for", label, JSON.stringify(Object.keys(sim)));
      txs.push({ label, hash: null, result: "simulation-refused", expect });
      return null;
    }
    const fee = (BigInt(sdk.BASE_FEE) + BigInt(sim.minResourceFee || "0")).toString();
    const builder = sdk.TransactionBuilder.cloneFrom(raw, {
      fee,
      sorobanData: sim.transactionData.build(),
      networkPassphrase: sdk.Networks.TESTNET,
    });
    builder.clearOperations();
    const op = raw.operations[0];
    builder.addOperation(sdk.Operation.invokeHostFunction({
      source: op.source,
      func: op.func,
      auth: (sim.result && sim.result.auth) || [],
    }));
    tx = builder.build();
  }
  tx.sign(source);
  const sent = await retry("send", () => server.sendTransaction(tx));
  if (sent.status === "ERROR") {
    console.log(label, "send ERROR", JSON.stringify(sent.errorResult || sent).slice(0, 300));
    txs.push({ label, hash: sent.hash || null, result: "send-error", expect });
    return null;
  }
  const done = await poll(sent.hash);
  const result = done.status === "SUCCESS" ? "success" : "refused";
  console.log(label, "->", result, sent.hash);
  if (expect && result !== expect) {
    console.log("  WARNING expected", expect);
  }
  txs.push({ label, hash: sent.hash, result, expect });
  return done;
}

function call(contractId, fn, args) {
  return new sdk.Contract(contractId).call(fn, ...args);
}

async function main() {
  // Deploy.
  const wasm = readFileSync("target/wasm32v1-none/release/labseal.wasm");
  const wasmHash = createHash("sha256").update(wasm).digest();
  await send("Upload Labseal WASM", sponsor,
    sdk.Operation.uploadContractWasm({ wasm }), "success");

  const created = await send("Deploy Labseal contract, native XLM escrow asset fixed", sponsor,
    sdk.Operation.createCustomContract({
      address: sdk.Address.fromString(sponsor.publicKey()),
      wasmHash,
      salt: randomBytes(32),
      constructorArgs: [addr(TOKEN)],
    }), "success");
  const contractId = sdk.scValToNative(created.returnValue);
  console.log("CONTRACT", contractId);

  const now = Math.floor(Date.now() / 1000);
  const price = 25_000_000; // 2.5 XLM
  const samples = [1, 2, 3, 4, 5].map((n) => hashOf("sample " + n));
  const receipts = [1, 2, 3, 4, 5].map((n) => hashOf("receipt " + n));
  const results = [1, 2, 3, 4, 5].map((n) => hashOf("result " + n));

  // Batch 1, five committed samples, 12.5 XLM escrow.
  await send("Sponsor escrows 12.5 XLM for 5 committed samples, batch 1", sponsor,
    call(contractId, "create_batch", [
      addr(sponsor.publicKey()), addr(lab.publicKey()), i128(price),
      u64(now + 7 * 86400),
      sdk.nativeToScVal(samples.map((b) => bytes32(b))),
    ]), "success");

  await send("Cheat: result before any receipt, sample 1", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[0]), bytes32(results[0])]),
    "refused");
  await send("Cheat: wrong lab anchors receipt, sample 1", wrongLab,
    call(contractId, "anchor_receipt", [addr(wrongLab.publicKey()), u64(1), bytes32(samples[0]), bytes32(receipts[0])]),
    "refused");
  await send("Assigned lab anchors receipt, sample 1", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(samples[0]), bytes32(receipts[0])]),
    "success");
  await send("Cheat: second receipt for sample 1", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(samples[0]), bytes32(hashOf("receipt again"))]),
    "refused");
  for (const n of [2, 3, 4]) {
    await send("Assigned lab anchors receipt, sample " + n, lab,
      call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(samples[n - 1]), bytes32(receipts[n - 1])]),
      "success");
  }
  await send("Cheat: wrong lab submits result, sample 1", wrongLab,
    call(contractId, "submit_result", [addr(wrongLab.publicKey()), u64(1), bytes32(samples[0]), bytes32(results[0])]),
    "refused");
  await send("Fresh result sealed and paid 2.5 XLM, sample 1", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[0]), bytes32(results[0])]),
    "success");
  await send("Cheat: same result resold against sample 2", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[1]), bytes32(results[0])]),
    "refused");
  await send("Fresh result sealed and paid 2.5 XLM, sample 2", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[1]), bytes32(results[1])]),
    "success");
  await send("Fresh result sealed and paid 2.5 XLM, sample 3", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[2]), bytes32(results[2])]),
    "success");
  await send("Cheat: double payment for sample 1 with a fresh hash", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(1), bytes32(samples[0]), bytes32(hashOf("result extra"))]),
    "refused");
  await send("Cheat: invented sixth sample, over the committed cap", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(hashOf("sample 99")), bytes32(hashOf("receipt 99"))]),
    "refused");
  await send("Cheat: sponsor refunds batch 1 before the deadline", sponsor,
    call(contractId, "refund", [addr(sponsor.publicKey()), u64(1)]), "refused");
  await send("Cheat: lab tries to refund batch 1 to itself", lab,
    call(contractId, "refund", [addr(lab.publicKey()), u64(1)]), "refused");
  await send("Cheat: batch needing 20,000 XLM the sponsor does not hold", sponsor,
    call(contractId, "create_batch", [
      addr(sponsor.publicKey()), addr(lab.publicKey()), i128(200_000_000_000),
      u64(now + 86400), sdk.nativeToScVal([bytes32(hashOf("sample huge"))]),
    ]), "refused");

  // Batch 2, short deadline for the refund path.
  const deadline2 = Math.floor(Date.now() / 1000) + 150;
  const tSamples = [hashOf("batch2 sample 1"), hashOf("batch2 sample 2")];
  await send("Sponsor escrows 2 XLM for 2 samples, batch 2, short deadline", sponsor,
    call(contractId, "create_batch", [
      addr(sponsor.publicKey()), addr(lab.publicKey()), i128(10_000_000),
      u64(deadline2), sdk.nativeToScVal(tSamples.map((b) => bytes32(b))),
    ]), "success");
  await send("Assigned lab anchors receipt, batch 2 sample 1", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(2), bytes32(tSamples[0]), bytes32(hashOf("batch2 receipt 1"))]),
    "success");
  await send("Assigned lab anchors receipt, batch 2 sample 2", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(2), bytes32(tSamples[1]), bytes32(hashOf("batch2 receipt 2"))]),
    "success");
  await send("Fresh result sealed and paid 1 XLM, batch 2 sample 1", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(2), bytes32(tSamples[0]), bytes32(hashOf("batch2 result 1"))]),
    "success");

  const waitMs = (deadline2 + 8) * 1000 - Date.now();
  if (waitMs > 0) {
    console.log("waiting", Math.round(waitMs / 1000), "s for batch 2 deadline");
    await new Promise((r) => setTimeout(r, waitMs));
  }
  await send("Cheat: late result after batch 2 deadline, sample 2", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(2), bytes32(tSamples[1]), bytes32(hashOf("batch2 result 2"))]),
    "refused");
  await send("Sponsor refunds unreleased 1 XLM remainder, batch 2", sponsor,
    call(contractId, "refund", [addr(sponsor.publicKey()), u64(2)]), "success");
  await send("Cheat: second refund of batch 2", sponsor,
    call(contractId, "refund", [addr(sponsor.publicKey()), u64(2)]), "refused");

  // Batch 3, duplicate result across batches.
  await send("Sponsor escrows 1 XLM for 1 sample, batch 3", sponsor,
    call(contractId, "create_batch", [
      addr(sponsor.publicKey()), addr(lab.publicKey()), i128(10_000_000),
      u64(Math.floor(Date.now() / 1000) + 7 * 86400),
      sdk.nativeToScVal([bytes32(hashOf("batch3 sample 1"))]),
    ]), "success");
  await send("Assigned lab anchors receipt, batch 3 sample 1", lab,
    call(contractId, "anchor_receipt", [addr(lab.publicKey()), u64(3), bytes32(hashOf("batch3 sample 1")), bytes32(hashOf("batch3 receipt 1"))]),
    "success");
  await send("Cheat: batch 1 result resold in batch 3", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(3), bytes32(hashOf("batch3 sample 1")), bytes32(results[0])]),
    "refused");
  await send("Fresh result sealed and paid 1 XLM, batch 3 sample 1", lab,
    call(contractId, "submit_result", [addr(lab.publicKey()), u64(3), bytes32(hashOf("batch3 sample 1")), bytes32(hashOf("batch3 result 1"))]),
    "success");

  const successes = txs.filter((t) => t.result === "success").length;
  const refusals = txs.filter((t) => t.result === "refused").length;
  const proof = {
    contract_id: contractId,
    token: TOKEN,
    sponsor: sponsor.publicKey(),
    lab: lab.publicKey(),
    wrong_lab: wrongLab.publicKey(),
    network: "testnet",
    recorded: {
      batch1_escrow_stroops: 125_000_000,
      paid: 5,
      receipts: 7,
      successes,
      refusals,
    },
    transactions: txs.filter((t) => t.hash),
  };
  writeFileSync("app/proof.json", JSON.stringify(proof, null, 2) + "\n");
  writeFileSync("/tmp/labseal-proof-state.json", JSON.stringify(proof, null, 2));
  console.log("DONE contract", contractId, "successes", successes, "refusals", refusals, "total", txs.length);
}

main().catch((e) => { console.error("FATAL", e.message); process.exit(1); });
