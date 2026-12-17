#![no_std]

//! Labseal
//!
//! Problem: a research sponsor pays a lab for samples and results, but cannot
//! prove which sample produced which result, or stop the same result being
//! sold twice.
//!
//! A sponsor escrows XLM for a committed set of sample hashes and names one
//! assigned lab. The lab anchors a receipt hash per sample, then submits a
//! result hash bound to that sample. The contract releases the batch price
//! per fresh result only. Duplicate result hashes, wrong lab, unreceived
//! samples, double payment and over-cap release are refused on-chain.
//!
//! No patient or sample data goes on-chain, only hashes. The contract proves
//! uniqueness, binding, order and payment. It cannot prove the science is
//! true.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, BytesN,
    Env, Vec,
};

/// Hard cap on price per result, in stroops. 1 XLM is 10,000,000 stroops,
/// so this cap is 100,000,000 XLM per result. It exists to keep every
/// multiplication far from overflow, not as a pricing opinion.
const MAX_PRICE: i128 = 1_000_000_000_000_000;
const MAX_SAMPLES: u32 = 100;
const MAX_DEADLINE_SPAN: u64 = 31_536_000; // one year in seconds
const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND: u32 = 500_000;

const STATE_REGISTERED: u32 = 0;
const STATE_RECEIVED: u32 = 1;
const STATE_PAID: u32 = 2;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidPrice = 1,
    InvalidSampleCount = 2,
    InvalidDeadline = 3,
    LabEqualsSponsor = 4,
    DuplicateSample = 5,
    ZeroHash = 6,
    BatchNotFound = 7,
    SampleNotFound = 8,
    WrongLab = 9,
    WrongSponsor = 10,
    BatchExpired = 11,
    AlreadyReceived = 12,
    UnreceivedSample = 13,
    AlreadyPaid = 14,
    DuplicateResult = 15,
    OverCap = 16,
    EarlyRefund = 17,
    NothingToRefund = 18,
    Overflow = 19,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Batch {
    pub sponsor: Address,
    pub lab: Address,
    pub price: i128,
    pub sample_count: u32,
    pub received_count: u32,
    pub paid_count: u32,
    pub escrow_total: i128,
    pub released: i128,
    pub refunded: i128,
    pub deadline: u64,
    pub created_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sample {
    pub state: u32,
    pub receipt_hash: BytesN<32>,
    pub result_hash: BytesN<32>,
    pub received_at: u64,
    pub paid_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stats {
    pub batches: u64,
    pub samples_registered: u64,
    pub receipts: u64,
    pub paid: u64,
    pub released_total: i128,
    pub refunded_total: i128,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    NextBatch,
    Stats,
    Batch(u64),
    Sample(u64, BytesN<32>),
    ResultUsed(BytesN<32>),
}

#[contractevent]
pub struct BatchCreated {
    #[topic]
    pub batch_id: u64,
    pub sponsor: Address,
    pub lab: Address,
    pub price: i128,
    pub sample_count: u32,
    pub escrow_total: i128,
    pub deadline: u64,
}

#[contractevent]
pub struct ReceiptAnchored {
    #[topic]
    pub batch_id: u64,
    #[topic]
    pub sample_hash: BytesN<32>,
    pub receipt_hash: BytesN<32>,
}

#[contractevent]
pub struct ResultPaid {
    #[topic]
    pub batch_id: u64,
    #[topic]
    pub sample_hash: BytesN<32>,
    pub result_hash: BytesN<32>,
    pub amount: i128,
    pub lab: Address,
}

#[contractevent]
pub struct Refunded {
    #[topic]
    pub batch_id: u64,
    pub sponsor: Address,
    pub amount: i128,
}

#[contract]
pub struct Labseal;

fn zero_hash(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[0u8; 32])
}

fn is_zero(env: &Env, hash: &BytesN<32>) -> bool {
    *hash == zero_hash(env)
}

fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
}

fn load_batch(env: &Env, batch_id: u64) -> Result<Batch, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Batch(batch_id))
        .ok_or(Error::BatchNotFound)
}

fn save_batch(env: &Env, batch_id: u64, batch: &Batch) {
    let key = DataKey::Batch(batch_id);
    env.storage().persistent().set(&key, batch);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn load_sample(env: &Env, batch_id: u64, sample_hash: &BytesN<32>) -> Result<Sample, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Sample(batch_id, sample_hash.clone()))
        .ok_or(Error::SampleNotFound)
}

fn save_sample(env: &Env, batch_id: u64, sample_hash: &BytesN<32>, sample: &Sample) {
    let key = DataKey::Sample(batch_id, sample_hash.clone());
    env.storage().persistent().set(&key, sample);
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
}

fn load_stats(env: &Env) -> Stats {
    env.storage()
        .instance()
        .get(&DataKey::Stats)
        .unwrap_or(Stats {
            batches: 0,
            samples_registered: 0,
            receipts: 0,
            paid: 0,
            released_total: 0,
            refunded_total: 0,
        })
}

fn save_stats(env: &Env, stats: &Stats) {
    env.storage().instance().set(&DataKey::Stats, stats);
}

#[contractimpl]
impl Labseal {
    /// The escrow asset is fixed at deploy time. For Full Orbit this is the
    /// native XLM Stellar Asset Contract on testnet.
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::NextBatch, &1u64);
        save_stats(&env, &load_stats(&env));
        extend_instance(&env);
    }

    pub fn token(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Token).unwrap()
    }

    /// Sponsor escrows price times sample count and commits the exact
    /// sample hash set. Only the named lab can work this batch.
    pub fn create_batch(
        env: Env,
        sponsor: Address,
        lab: Address,
        price: i128,
        deadline: u64,
        sample_hashes: Vec<BytesN<32>>,
    ) -> Result<u64, Error> {
        sponsor.require_auth();
        extend_instance(&env);

        if price <= 0 || price > MAX_PRICE {
            return Err(Error::InvalidPrice);
        }
        let count = sample_hashes.len();
        if count == 0 || count > MAX_SAMPLES {
            return Err(Error::InvalidSampleCount);
        }
        if lab == sponsor {
            return Err(Error::LabEqualsSponsor);
        }
        let now = env.ledger().timestamp();
        if deadline <= now || deadline > now + MAX_DEADLINE_SPAN {
            return Err(Error::InvalidDeadline);
        }
        let escrow_total = price
            .checked_mul(count as i128)
            .ok_or(Error::Overflow)?;

        let batch_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextBatch)
            .unwrap_or(1);

        // Register samples first. A duplicate inside the list, or a zero
        // hash, refuses the whole batch before any money moves.
        for sample_hash in sample_hashes.iter() {
            if is_zero(&env, &sample_hash) {
                return Err(Error::ZeroHash);
            }
            let key = DataKey::Sample(batch_id, sample_hash.clone());
            if env.storage().persistent().has(&key) {
                return Err(Error::DuplicateSample);
            }
            save_sample(
                &env,
                batch_id,
                &sample_hash,
                &Sample {
                    state: STATE_REGISTERED,
                    receipt_hash: zero_hash(&env),
                    result_hash: zero_hash(&env),
                    received_at: 0,
                    paid_at: 0,
                },
            );
        }

        let batch = Batch {
            sponsor: sponsor.clone(),
            lab: lab.clone(),
            price,
            sample_count: count,
            received_count: 0,
            paid_count: 0,
            escrow_total,
            released: 0,
            refunded: 0,
            deadline,
            created_at: now,
        };
        save_batch(&env, batch_id, &batch);
        env.storage()
            .instance()
            .set(&DataKey::NextBatch, &(batch_id + 1));

        let mut stats = load_stats(&env);
        stats.batches += 1;
        stats.samples_registered += count as u64;
        save_stats(&env, &stats);

        // Escrow backing. If the sponsor cannot cover the full batch, the
        // transfer fails and the whole transaction rolls back, so no
        // unfunded batch can exist.
        let token_client = token::Client::new(&env, &Self::token(env.clone()));
        token_client.transfer(
            &sponsor,
            &env.current_contract_address(),
            &escrow_total,
        );

        BatchCreated {
            batch_id,
            sponsor,
            lab,
            price,
            sample_count: count,
            escrow_total,
            deadline,
        }
        .publish(&env);

        Ok(batch_id)
    }

    /// Assigned lab anchors proof that a committed sample physically
    /// arrived. Receipt hash is a hash of the off-chain receipt record.
    pub fn anchor_receipt(
        env: Env,
        lab: Address,
        batch_id: u64,
        sample_hash: BytesN<32>,
        receipt_hash: BytesN<32>,
    ) -> Result<(), Error> {
        lab.require_auth();
        extend_instance(&env);

        let mut batch = load_batch(&env, batch_id)?;
        if lab != batch.lab {
            return Err(Error::WrongLab);
        }
        let now = env.ledger().timestamp();
        if now > batch.deadline {
            return Err(Error::BatchExpired);
        }
        if is_zero(&env, &receipt_hash) {
            return Err(Error::ZeroHash);
        }
        let mut sample = load_sample(&env, batch_id, &sample_hash)?;
        if sample.state != STATE_REGISTERED {
            return Err(Error::AlreadyReceived);
        }

        sample.state = STATE_RECEIVED;
        sample.receipt_hash = receipt_hash.clone();
        sample.received_at = now;
        save_sample(&env, batch_id, &sample_hash, &sample);

        batch.received_count += 1;
        save_batch(&env, batch_id, &batch);

        let mut stats = load_stats(&env);
        stats.receipts += 1;
        save_stats(&env, &stats);

        ReceiptAnchored {
            batch_id,
            sample_hash,
            receipt_hash,
        }
        .publish(&env);
        Ok(())
    }

    /// Assigned lab submits a result hash bound to a received sample.
    /// Payment releases only if the result hash is globally fresh.
    pub fn submit_result(
        env: Env,
        lab: Address,
        batch_id: u64,
        sample_hash: BytesN<32>,
        result_hash: BytesN<32>,
    ) -> Result<i128, Error> {
        lab.require_auth();
        extend_instance(&env);

        let mut batch = load_batch(&env, batch_id)?;
        if lab != batch.lab {
            return Err(Error::WrongLab);
        }
        let now = env.ledger().timestamp();
        if now > batch.deadline {
            return Err(Error::BatchExpired);
        }
        if is_zero(&env, &result_hash) {
            return Err(Error::ZeroHash);
        }
        let mut sample = load_sample(&env, batch_id, &sample_hash)?;
        if sample.state == STATE_REGISTERED {
            return Err(Error::UnreceivedSample);
        }
        if sample.state == STATE_PAID {
            return Err(Error::AlreadyPaid);
        }
        let result_key = DataKey::ResultUsed(result_hash.clone());
        if env.storage().persistent().has(&result_key) {
            return Err(Error::DuplicateResult);
        }
        if batch.paid_count >= batch.sample_count {
            return Err(Error::OverCap);
        }
        let new_released = batch
            .released
            .checked_add(batch.price)
            .ok_or(Error::Overflow)?;
        if new_released > batch.escrow_total {
            return Err(Error::OverCap);
        }

        // State before sends. Mark the sample paid, burn the result hash
        // globally, and book the release before tokens move.
        sample.state = STATE_PAID;
        sample.result_hash = result_hash.clone();
        sample.paid_at = now;
        save_sample(&env, batch_id, &sample_hash, &sample);

        env.storage().persistent().set(&result_key, &batch_id);
        env.storage()
            .persistent()
            .extend_ttl(&result_key, TTL_THRESHOLD, TTL_EXTEND);

        batch.paid_count += 1;
        batch.released = new_released;
        save_batch(&env, batch_id, &batch);

        let mut stats = load_stats(&env);
        stats.paid += 1;
        stats.released_total += batch.price;
        save_stats(&env, &stats);

        let token_client = token::Client::new(&env, &Self::token(env.clone()));
        token_client.transfer(
            &env.current_contract_address(),
            &lab,
            &batch.price,
        );

        ResultPaid {
            batch_id,
            sample_hash,
            result_hash,
            amount: batch.price,
            lab,
        }
        .publish(&env);
        Ok(batch.price)
    }

    /// Sponsor reclaims only the unreleased remainder, only after the
    /// deadline. Released payment for sealed results is never touched.
    pub fn refund(env: Env, sponsor: Address, batch_id: u64) -> Result<i128, Error> {
        sponsor.require_auth();
        extend_instance(&env);

        let mut batch = load_batch(&env, batch_id)?;
        if sponsor != batch.sponsor {
            return Err(Error::WrongSponsor);
        }
        let now = env.ledger().timestamp();
        if now <= batch.deadline {
            return Err(Error::EarlyRefund);
        }
        let remaining = batch.escrow_total - batch.released - batch.refunded;
        if remaining <= 0 {
            return Err(Error::NothingToRefund);
        }

        // Book the refund before tokens move.
        batch.refunded += remaining;
        save_batch(&env, batch_id, &batch);

        let mut stats = load_stats(&env);
        stats.refunded_total += remaining;
        save_stats(&env, &stats);

        let token_client = token::Client::new(&env, &Self::token(env.clone()));
        token_client.transfer(
            &env.current_contract_address(),
            &sponsor,
            &remaining,
        );

        Refunded {
            batch_id,
            sponsor,
            amount: remaining,
        }
        .publish(&env);
        Ok(remaining)
    }

    pub fn get_batch(env: Env, batch_id: u64) -> Option<Batch> {
        env.storage()
            .persistent()
            .get(&DataKey::Batch(batch_id))
    }

    pub fn get_sample(env: Env, batch_id: u64, sample_hash: BytesN<32>) -> Option<Sample> {
        env.storage()
            .persistent()
            .get(&DataKey::Sample(batch_id, sample_hash))
    }

    pub fn result_used(env: Env, result_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ResultUsed(result_hash))
    }

    pub fn stats(env: Env) -> Stats {
        load_stats(&env)
    }
}

#[cfg(test)]
mod test;
