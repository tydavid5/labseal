// Labseal cheat attempts as real testnet transactions.
// Simulation of a refused call returns only the contract error, with no
// footprint and no auth entries, so this script builds a generous
// footprint and a source-account auth entry by hand and submits anyway.
// The contract refusal is then recorded on-chain, fee paid, state
// unchanged. Run after scripts/proof.mjs. Merges refused transactions
// into app/proof.json. Keys arrive by environment, never printed.

import * as sdk from "@stellar/stellar-sdk";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";

const RPC_URL = "https://soroban-testnet.stellar.org";
const TOKEN = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
const WASM_HASH = Buffer.from(
  "a5eb4aac02a36e74930e2c2074e3e9df508a5f62b9d677983e3d7f8e28ae1061", "hex");
const server = new sdk.rpc.Server(RPC_URL, { timeout: 45000 });
const proof = JSON.parse(readFileSync("app/proof.json", "utf8"));
const CONTRACT = proof.contract_id;

function loadKey(envName) {
  const secret = process.env[envName];
  if (!secret) throw new Error("missing env " + envName);
  return sdk.Keypair.fromSecret(secret.trim());
}
const sponsor = loadKey("LABSEAL_SPONSOR_SECRET");
const lab = loadKey("LABSEAL_LAB_SECRET");
const wrongLab = loadKey("LABSEAL_WRONGLAB_SECRET");

function hashOf(label) {
  return createHash("sha256").update("labseal " + label).digest();
}
function addr(a) { return sdk.nativeToScVal(a, { type: "address" }); }
function bytes32(buf) { return sdk.nativeToScVal(buf, { type: "bytes" }); }
function i128(n) { return sdk.nativeToScVal(BigInt(n), { type: "i128" }); }
function u64(n) { return sdk.nativeToScVal(BigInt(n), { type: "u64" }); }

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

const x = sdk.xdr;
function contractDataKey(contractId, keyScVal) {
  return x.LedgerKey.contractData(new x.LedgerKeyContractData({
    contract: sdk.Address.fromString(contractId).toScAddress(),
    key: keyScVal,
    durability: x.ContractDataDurability.persistent,
  }));
}
function instanceKey(contractId) {
  return contractDataKey(contractId, x.ScVal.scvLedgerKeyContractInstance());
}
function sym(s) { return x.ScVal.scvSymbol(s); }
function vec(parts) { return x.ScVal.scvVec(parts); }
function balanceKey(who) {
  return contractDataKey(TOKEN, vec([sym("Balance"), addr(who)]));
}
function accountKey(pub) {
  return x.LedgerKey.account(new x.LedgerKeyAccount({
    accountId: x.PublicKey.publicKeyTypeEd25519(
      sdk.StrKey.decodeEd25519PublicKey(pub)),
  }));
}

function footprint(sourcePub, batchId, sampleHash, resultHash) {
  const readOnly = [
    x.LedgerKey.contractCode(new x.LedgerKeyContractCode({ hash: WASM_HASH })),
    instanceKey(TOKEN),
  ];
  const readWrite = [
    accountKey(sourcePub),
    instanceKey(CONTRACT),
    balanceKey(CONTRACT),
    balanceKey(sponsor.publicKey()),
    balanceKey(lab.publicKey()),
    balanceKey(wrongLab.publicKey()),
  ];
  if (batchId) {
    readWrite.push(contractDataKey(CONTRACT,
      vec([sym("Batch"), x.ScVal.scvU64(BigInt(batchId))])));
  }
  if (batchId && sampleHash) {
    readWrite.push(contractDataKey(CONTRACT,
      vec([sym("Sample"), x.ScVal.scvU64(BigInt(batchId)), bytes32(sampleHash)])));
  }
  if (resultHash) {
    readWrite.push(contractDataKey(CONTRACT,
      vec([sym("ResultUsed"), bytes32(resultHash)])));
  }
  // Next batch slots, for the overfund create attempt.
  readWrite.push(contractDataKey(CONTRACT,
    vec([sym("Sample"), x.ScVal.scvU64(4n), bytes32(hashOf("sample huge"))])));
  readWrite.push(contractDataKey(CONTRACT,
    vec([sym("Batch"), x.ScVal.scvU64(4n)])));
  return { readOnly, readWrite };
}

function invocation(contractId, fn, args, subInvocations) {
  return new x.SorobanAuthorizedInvocation({
    function: x.SorobanAuthorizedFunction
      .sorobanAuthorizedFunctionTypeContractFn(new x.InvokeContractArgs({
        contractAddress: sdk.Address.fromString(contractId).toScAddress(),
        functionName: fn,
        args,
      })),
    subInvocations: subInvocations || [],
  });
}

// Source-account auth entry. The cheat caller signs the transaction, so
// require_auth for that same address passes and the contract itself is
// what refuses the call. For create_batch the escrow transfer out of
// the sponsor is a sub-invocation and must be in the auth tree too.
function authEntry(fn, args) {
  const subs = [];
  if (fn === "create_batch") {
    const price = sdk.scValToNative(args[2]);
    const count = BigInt(sdk.scValToNative(args[4]).length);
    subs.push(invocation(TOKEN, "transfer", [
      addr(sponsor.publicKey()), addr(CONTRACT), i128(price * count),
    ]));
  }
  return new x.SorobanAuthorizationEntry({
    credentials: x.SorobanCredentials.sorobanCredentialsSourceAccount(),
    rootInvocation: invocation(CONTRACT, fn, args, subs),
  });
}

function errorCodeOf(done) {
  if (!done || !done.diagnosticEventsXdr) return null;
  for (const e of done.diagnosticEventsXdr) {
    const ev = typeof e === "string"
      ? x.DiagnosticEvent.fromXDR(e, "base64") : e;
    const text = JSON.stringify(ev, (k, v) =>
      v && v.type === "Buffer" ? undefined : v);
    const m = text.match(/"error":\{"contract":(\d+)\}/);
    if (m) return Number(m[1]);
  }
  return null;
}

async function cheat(label, source, fn, args, batchId, sampleHash, resultHash) {
  const account = await retry("getAccount", () => server.getAccount(source.publicKey()));
  const func = x.HostFunction.hostFunctionTypeInvokeContract(
    new x.InvokeContractArgs({
      contractAddress: sdk.Address.fromString(CONTRACT).toScAddress(),
      functionName: fn,
      args,
    }));
  const op = sdk.Operation.invokeHostFunction({
    func, auth: [authEntry(fn, args)],
  });
  const raw = new sdk.TransactionBuilder(account, {
    fee: sdk.BASE_FEE,
    networkPassphrase: sdk.Networks.TESTNET,
  }).addOperation(op).setTimeout(120).build();

  const fp = footprint(source.publicKey(), batchId, sampleHash, resultHash);
  const resourceFee = 2_000_000;
  const sorobanData = new sdk.SorobanDataBuilder()
    .setFootprint(fp.readOnly, fp.readWrite)
    .setResources(5_000_000, 100_000, 100_000)
    .setResourceFee(resourceFee)
    .build();
  const builder = sdk.TransactionBuilder.cloneFrom(raw, {
    fee: (BigInt(sdk.BASE_FEE) + BigInt(resourceFee)).toString(),
    sorobanData,
    networkPassphrase: sdk.Networks.TESTNET,
  });
  const tx = builder.build();
  tx.sign(source);
  const sent = await retry("send", () => server.sendTransaction(tx));
  if (sent.status === "ERROR") {
    console.log(label, "send ERROR", JSON.stringify(sent).slice(0, 400));
    return;
  }
  let done = null;
  for (let i = 0; i < 60; i++) {
    const res = await retry("getTransaction", () => server.getTransaction(sent.hash));
    if (res.status === "SUCCESS" || res.status === "FAILED") { done = res; break; }
    await new Promise((r) => setTimeout(r, 2000));
  }
  const result = done && done.status === "SUCCESS" ? "success" : "refused";
  const errorCode = errorCodeOf(done);
  console.log(label, "->", result, sent.hash, "contract error", errorCode);
  if (result === "success") console.log("  WARNING cheat succeeded, investigate");
  proof.transactions.push({
    label, hash: sent.hash, result, expect: "refused", error_code: errorCode,
  });
}

async function main() {
  const s = [1, 2, 3, 4, 5].map((n) => hashOf("sample " + n));
  const r = [1, 2, 3, 4, 5].map((n) => hashOf("result " + n));
  const now = Math.floor(Date.now() / 1000);

  // State after proof.mjs: batch 1 samples 1 to 3 paid, sample 4
  // received, sample 5 committed only. Batch 2 refunded after its
  // deadline. Batch 3 sample paid.
  await cheat("Cheat: same result resold against sample 4", lab,
    "submit_result", [addr(lab.publicKey()), u64(1), bytes32(s[3]), bytes32(r[0])],
    1, s[3], r[0]);
  await cheat("Cheat: result before any receipt, sample 5", lab,
    "submit_result", [addr(lab.publicKey()), u64(1), bytes32(s[4]), bytes32(r[4])],
    1, s[4], r[4]);
  await cheat("Cheat: wrong lab anchors receipt, sample 5", wrongLab,
    "anchor_receipt", [addr(wrongLab.publicKey()), u64(1), bytes32(s[4]), bytes32(hashOf("receipt 5"))],
    1, s[4], null);
  await cheat("Cheat: wrong lab submits result, sample 4", wrongLab,
    "submit_result", [addr(wrongLab.publicKey()), u64(1), bytes32(s[3]), bytes32(r[3])],
    1, s[3], r[3]);
  await cheat("Cheat: second receipt for sample 4", lab,
    "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(s[3]), bytes32(hashOf("receipt again"))],
    1, s[3], null);
  await cheat("Cheat: double payment for sample 1 with a fresh hash", lab,
    "submit_result", [addr(lab.publicKey()), u64(1), bytes32(s[0]), bytes32(hashOf("result extra"))],
    1, s[0], hashOf("result extra"));
  await cheat("Cheat: invented sixth sample, over the committed cap", lab,
    "anchor_receipt", [addr(lab.publicKey()), u64(1), bytes32(hashOf("sample 99")), bytes32(hashOf("receipt 99"))],
    1, hashOf("sample 99"), null);
  await cheat("Cheat: sponsor refunds batch 1 before the deadline", sponsor,
    "refund", [addr(sponsor.publicKey()), u64(1)], 1, null, null);
  await cheat("Cheat: lab tries to refund batch 1 to itself", lab,
    "refund", [addr(lab.publicKey()), u64(1)], 1, null, null);
  await cheat("Cheat: batch 3 result resold in batch 1, sample 4", lab,
    "submit_result", [addr(lab.publicKey()), u64(1), bytes32(s[3]), bytes32(hashOf("batch3 result 1"))],
    1, s[3], hashOf("batch3 result 1"));
  await cheat("Cheat: late result after batch 2 deadline, sample 2", lab,
    "submit_result", [addr(lab.publicKey()), u64(2), bytes32(hashOf("batch2 sample 2")), bytes32(hashOf("batch2 result 2"))],
    2, hashOf("batch2 sample 2"), hashOf("batch2 result 2"));
  await cheat("Cheat: second refund of batch 2", sponsor,
    "refund", [addr(sponsor.publicKey()), u64(2)], 2, null, null);
  await cheat("Cheat: batch needing 20,000 XLM the sponsor does not hold", sponsor,
    "create_batch", [
      addr(sponsor.publicKey()), addr(lab.publicKey()), i128(200_000_000_000),
      u64(now + 86400), sdk.nativeToScVal([bytes32(hashOf("sample huge"))]),
    ], null, null, null);

  proof.recorded.successes = proof.transactions.filter((t) => t.result === "success").length;
  proof.recorded.refusals = proof.transactions.filter((t) => t.result === "refused").length;
  writeFileSync("app/proof.json", JSON.stringify(proof, null, 2) + "\n");
  console.log("DONE successes", proof.recorded.successes,
    "refusals", proof.recorded.refusals, "total", proof.transactions.length);
}

main().catch((e) => { console.error("FATAL", e.message); process.exit(1); });
