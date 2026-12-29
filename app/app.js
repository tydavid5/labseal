"use strict";

// Labseal judge path. No wallet, no signup.
// Live numbers come from a read-only simulation against Stellar testnet.
// If that read fails, recorded proof numbers show and the badge says so.
// The cheat panel is a labelled simulation that mirrors contract rules.

const RPC_URL = "https://soroban-testnet.stellar.org";
const EXPLORER = "https://stellar.expert/explorer/testnet";

let proof = null;

function el(id) { return document.getElementById(id); }
function shortHash(h) { return h ? h.slice(0, 8) + "..." + h.slice(-6) : "-"; }
function xlm(stroops) {
  const n = Number(stroops) / 1e7;
  return (Math.round(n * 100) / 100).toString();
}

async function loadProof() {
  const res = await fetch("proof.json", { cache: "no-store" });
  if (!res.ok) throw new Error("proof.json " + res.status);
  proof = await res.json();
  el("contract-id").textContent = proof.contract_id;
  el("contract-link").href = EXPLORER + "/contract/" + proof.contract_id;
  renderProofRows();
  showRecordedStats("Recorded proof");
}

function showRecordedStats(badgeText) {
  const r = proof.recorded;
  el("stat-escrow").textContent = xlm(r.batch1_escrow_stroops);
  el("stat-paid").textContent = r.paid;
  el("stat-receipts").textContent = r.receipts;
  el("stat-refusals").textContent = r.refusals;
  const badge = el("live-badge");
  badge.textContent = badgeText;
  badge.classList.remove("live");
  el("live-note").textContent =
    "Showing the recorded testnet proof numbers. Each one links to a real transaction below.";
}

function renderProofRows() {
  const rows = proof.transactions.map(function (tx) {
    const ok = tx.result === "success";
    return "<tr><td>" + tx.label + "</td>" +
      "<td><span class=\"res " + (ok ? "ok" : "no") + "\">" +
      (ok ? "Sealed" : "Refused") + "</span></td>" +
      "<td class=\"mono\"><a href=\"" + EXPLORER + "/tx/" + tx.hash +
      "\" target=\"_blank\" rel=\"noopener\">" + shortHash(tx.hash) + "</a></td></tr>";
  }).join("");
  el("proof-rows").innerHTML = rows;
  el("proof-lede").textContent =
    proof.transactions.length + " real Stellar testnet transactions: " +
    proof.recorded.successes + " succeeded, " + proof.recorded.refusals +
    " cheat or invalid attempts were refused on-chain. The fee was paid and nothing changed.";
}

async function readLiveStats() {
  // Read-only simulation. No signing, no wallet, no fee.
  const sdk = window.StellarSdk;
  if (!sdk) throw new Error("Stellar SDK bundle failed to load");
  const server = new sdk.rpc.Server(RPC_URL);
  const account = await server.getAccount(proof.sponsor);
  const contract = new sdk.Contract(proof.contract_id);

  async function simulate(fn, args) {
    const tx = new sdk.TransactionBuilder(account, {
      fee: sdk.BASE_FEE,
      networkPassphrase: sdk.Networks.TESTNET,
    }).addOperation(contract.call(fn, ...(args || [])))
      .setTimeout(30).build();
    const sim = await server.simulateTransaction(tx);
    if (!sdk.rpc.Api.isSimulationSuccess(sim) || !sim.result) {
      throw new Error("simulation failed for " + fn);
    }
    return sdk.scValToNative(sim.result.retval);
  }

  const stats = await simulate("stats");
  const batch = await simulate("get_batch", [sdk.nativeToScVal(1n, { type: "u64" })]);
  if (!stats || !batch) throw new Error("empty contract read");

  el("stat-escrow").textContent = xlm(batch.escrow_total);
  el("stat-paid").textContent = Number(stats.paid);
  el("stat-receipts").textContent = Number(stats.receipts);
  el("stat-refusals").textContent = proof.recorded.refusals;
  const badge = el("live-badge");
  badge.textContent = "Live from testnet";
  badge.classList.add("live");
  el("live-note").textContent =
    "The escrow, sealed result and arrival counts were just read from the live contract on Stellar testnet. Refusals are counted from the refused transactions below, because a refused call leaves nothing new to read back.";
}

// Simulated cheat demo. Mirrors the contract rules in the browser.
const demo = {
  price: 2.5,
  samples: [],
  usedResults: new Set(),
  balance: 0,
  duplicateRefused: false,
};
function demoReset() {
  demo.samples = [1, 2, 3].map(function (n) {
    return { n: n, state: "registered", result: null };
  });
  demo.usedResults = new Set();
  demo.balance = 0;
  demo.duplicateRefused = false;
  hideRefusalStamp();
  renderDemo();
  logDemo("dim", "Demo reset. Record a sample arrival to start.");
}
function setJourney(id, cls, stampText) {
  const step = el(id);
  if (!step) return;
  step.className = "jstep" + (cls ? " " + cls : "");
  step.querySelector(".jstamp").textContent = stampText;
}
function renderJourney() {
  const anyReceived = demo.samples.some(function (s) { return s.state !== "registered"; });
  const anyPaid = demo.samples.some(function (s) { return s.state === "paid"; });
  setJourney("journey-received", anyReceived ? "done" : "", anyReceived ? "Received" : "Awaiting");
  setJourney("journey-sealed", anyPaid ? "done" : "", anyPaid ? "Sealed" : "Awaiting");
  setJourney("journey-paid", anyPaid ? "done" : "", anyPaid ? "Paid" : "Awaiting");
  if (!demo.duplicateRefused) setJourney("journey-duplicate", "", "Try it");
}
function renderDemo() {
  el("demo-balance").textContent = demo.balance.toFixed(1) + " XLM";
  el("demo-samples").innerHTML = demo.samples.map(function (s) {
    const label = s.state === "paid" ? "Sealed and paid"
      : s.state === "received" ? "Arrival recorded" : "On the list, awaiting arrival";
    return "<div class=\"sample\"><h4>Sample 0" + s.n + "</h4>" +
      "<div class=\"hash mono\">sample hash 0" + s.n + "a1...c" + s.n + "</div>" +
      (s.result ? "<div class=\"hash mono\">result hash " + s.result + "</div>" : "") +
      "<div class=\"barcode\" aria-hidden=\"true\"></div>" +
      "<span class=\"state " + s.state + "\">" + label + "</span></div>";
  }).join("");
  renderJourney();
}
function showRefusalStamp() {
  const stamp = el("refusal-stamp");
  if (!stamp) return;
  stamp.classList.remove("show");
  void stamp.offsetWidth;
  stamp.classList.add("show");
}
function hideRefusalStamp() {
  const stamp = el("refusal-stamp");
  if (stamp) stamp.classList.remove("show");
}
function logDemo(kind, text) {
  if (kind === "no") showRefusalStamp();
  else if (kind === "ok") hideRefusalStamp();
  const log = el("demo-log");
  const p = document.createElement("p");
  p.className = kind;
  p.textContent = text;
  log.prepend(p);
  while (log.children.length > 5) log.removeChild(log.lastChild);
}
function demoReceipt() {
  const s = demo.samples.find(function (x) { return x.state === "registered"; });
  if (!s) { logDemo("dim", "Every sample already has an arrival record. Recording the same sample twice is refused on-chain."); return; }
  s.state = "received";
  renderDemo();
  logDemo("ok", "Arrival recorded for sample " + s.n + ". Only the lab chosen for the job could do that.");
}
function demoResult() {
  const s = demo.samples.find(function (x) { return x.state === "received"; });
  if (!s) {
    const waiting = demo.samples.some(function (x) { return x.state === "registered"; });
    logDemo("no", waiting
      ? "Refused. No arrival has been recorded yet, so no result can be paid. Arrival first, result second."
      : "All samples are sealed and paid. A second payment for any of them is refused.");
    return;
  }
  s.result = "r" + s.n + "f2...9d";
  s.state = "paid";
  demo.usedResults.add(s.result);
  demo.balance += demo.price;
  renderDemo();
  logDemo("ok", "Fresh result for sample " + s.n + " sealed. Labseal paid the lab 2.5 XLM.");
}
function demoDuplicate() {
  const paid = demo.samples.find(function (x) { return x.state === "paid"; });
  if (!paid) { logDemo("dim", "Seal one result first, then try to resell it."); return; }
  const target = demo.samples.find(function (x) { return x.state === "received"; });
  demo.duplicateRefused = true;
  setJourney("journey-duplicate", "refused", "Refused");
  logDemo("no", "Refused. Result hash " + paid.result + " was already paid" +
    (target ? " and cannot be sold again against sample " + target.n : "") +
    ". The same result can never be paid for again, in any batch.");
}
function demoWrongLab() {
  logDemo("no", "Refused. Only the lab chosen when the batch was created can record arrivals or send results. Wrong lab, no payment.");
}

el("btn-receipt").addEventListener("click", demoReceipt);
el("btn-result").addEventListener("click", demoResult);
el("btn-duplicate").addEventListener("click", demoDuplicate);
el("btn-wronglab").addEventListener("click", demoWrongLab);
el("btn-reset").addEventListener("click", demoReset);

demoReset();
loadProof()
  .then(readLiveStats)
  .catch(function () {
    if (proof) showRecordedStats("Recorded proof, live read failed");
    else {
      el("live-badge").textContent = "Proof failed to load";
      el("proof-rows").innerHTML = "<tr><td colspan=\"3\">Proof data failed to load. Reload the page.</td></tr>";
    }
  });
