use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    vec, Address, BytesN, Env, Vec,
};

const PRICE: i128 = 25_000_000; // 2.5 XLM in stroops
const NOW: u64 = 1_800_000_000;

struct Setup {
    env: Env,
    client: LabsealClient<'static>,
    token: Address,
    sponsor: Address,
    lab: Address,
    wrong_lab: Address,
}

fn hash(env: &Env, seed: u8) -> BytesN<32> {
    let mut bytes = [0u8; 32];
    bytes[0] = seed;
    bytes[31] = seed.wrapping_mul(7).wrapping_add(1);
    BytesN::from_array(env, &bytes)
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin);
    let token = sac.address();
    let sponsor = Address::generate(&env);
    let lab = Address::generate(&env);
    let wrong_lab = Address::generate(&env);
    StellarAssetClient::new(&env, &token).mint(&sponsor, &10_000_000_000);
    let contract_id = env.register(Labseal, (&token,));
    let client = LabsealClient::new(&env, &contract_id);
    Setup {
        env,
        client,
        token,
        sponsor,
        lab,
        wrong_lab,
    }
}

fn samples(env: &Env, seeds: &[u8]) -> Vec<BytesN<32>> {
    let mut out = Vec::new(env);
    for seed in seeds {
        out.push_back(hash(env, *seed));
    }
    out
}

fn make_batch(s: &Setup, seeds: &[u8]) -> u64 {
    s.client.create_batch(
        &s.sponsor,
        &s.lab,
        &PRICE,
        &(NOW + 86_400),
        &samples(&s.env, seeds),
    )
}

fn token_balance(s: &Setup, who: &Address) -> i128 {
    TokenClient::new(&s.env, &s.token).balance(who)
}

#[test]
fn happy_path_pays_per_fresh_result() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2, 3]);
    assert_eq!(batch, 1);
    // Escrow left the sponsor in full at creation.
    assert_eq!(token_balance(&s, &s.sponsor), 10_000_000_000 - 3 * PRICE);

    for seed in [1u8, 2, 3] {
        s.client
            .anchor_receipt(&s.lab, &batch, &hash(&s.env, seed), &hash(&s.env, 100 + seed));
        let paid = s.client.submit_result(
            &s.lab,
            &batch,
            &hash(&s.env, seed),
            &hash(&s.env, 200 + seed),
        );
        assert_eq!(paid, PRICE);
    }

    assert_eq!(token_balance(&s, &s.lab), 3 * PRICE);
    let view = s.client.get_batch(&batch).unwrap();
    assert_eq!(view.paid_count, 3);
    assert_eq!(view.received_count, 3);
    assert_eq!(view.released, 3 * PRICE);
    assert_eq!(view.refunded, 0);
    let stats = s.client.stats();
    assert_eq!(stats.batches, 1);
    assert_eq!(stats.paid, 3);
    assert_eq!(stats.released_total, 3 * PRICE);
    assert!(s.client.result_used(&hash(&s.env, 201)));
    assert!(!s.client.result_used(&hash(&s.env, 250)));
}

#[test]
fn duplicate_result_refused_for_second_sample() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2]);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 2), &hash(&s.env, 102));
    s.client
        .submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));
    // Same result sold again against sample 2.
    let err = s
        .client
        .try_submit_result(&s.lab, &batch, &hash(&s.env, 2), &hash(&s.env, 201));
    assert_eq!(err, Err(Ok(Error::DuplicateResult)));
    assert_eq!(token_balance(&s, &s.lab), PRICE);
    // A fresh result for sample 2 still pays. The refusal did not poison it.
    s.client
        .submit_result(&s.lab, &batch, &hash(&s.env, 2), &hash(&s.env, 202));
    assert_eq!(token_balance(&s, &s.lab), 2 * PRICE);
}

#[test]
fn duplicate_result_refused_across_batches() {
    let s = setup();
    let first = make_batch(&s, &[1]);
    let second = make_batch(&s, &[9]);
    s.client
        .anchor_receipt(&s.lab, &first, &hash(&s.env, 1), &hash(&s.env, 101));
    s.client
        .submit_result(&s.lab, &first, &hash(&s.env, 1), &hash(&s.env, 201));
    s.client
        .anchor_receipt(&s.lab, &second, &hash(&s.env, 9), &hash(&s.env, 109));
    let err =
        s.client
            .try_submit_result(&s.lab, &second, &hash(&s.env, 9), &hash(&s.env, 201));
    assert_eq!(err, Err(Ok(Error::DuplicateResult)));
}

#[test]
fn wrong_lab_cannot_receipt_or_result() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    let err = s.client.try_anchor_receipt(
        &s.wrong_lab,
        &batch,
        &hash(&s.env, 1),
        &hash(&s.env, 101),
    );
    assert_eq!(err, Err(Ok(Error::WrongLab)));
    // Sponsor is also not the lab.
    let err = s.client.try_anchor_receipt(
        &s.sponsor,
        &batch,
        &hash(&s.env, 1),
        &hash(&s.env, 101),
    );
    assert_eq!(err, Err(Ok(Error::WrongLab)));

    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    let err = s.client.try_submit_result(
        &s.wrong_lab,
        &batch,
        &hash(&s.env, 1),
        &hash(&s.env, 201),
    );
    assert_eq!(err, Err(Ok(Error::WrongLab)));
    assert_eq!(token_balance(&s, &s.wrong_lab), 0);
}

#[test]
fn result_before_receipt_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    let err =
        s.client
            .try_submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));
    assert_eq!(err, Err(Ok(Error::UnreceivedSample)));
    assert_eq!(token_balance(&s, &s.lab), 0);
}

#[test]
fn uncommitted_sample_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2, 3]);
    // Sample 77 was never committed by the sponsor. This is also the
    // over-cap path: a fourth paid sample cannot be invented.
    let err = s.client.try_anchor_receipt(
        &s.lab,
        &batch,
        &hash(&s.env, 77),
        &hash(&s.env, 177),
    );
    assert_eq!(err, Err(Ok(Error::SampleNotFound)));
    let err = s.client.try_submit_result(
        &s.lab,
        &batch,
        &hash(&s.env, 77),
        &hash(&s.env, 201),
    );
    assert_eq!(err, Err(Ok(Error::SampleNotFound)));
}

#[test]
fn double_pay_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    s.client
        .submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));
    // Fresh result hash, same sample. Still refused.
    let err =
        s.client
            .try_submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 202));
    assert_eq!(err, Err(Ok(Error::AlreadyPaid)));
    assert_eq!(token_balance(&s, &s.lab), PRICE);
}

#[test]
fn double_receipt_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    let err = s.client.try_anchor_receipt(
        &s.lab,
        &batch,
        &hash(&s.env, 1),
        &hash(&s.env, 102),
    );
    assert_eq!(err, Err(Ok(Error::AlreadyReceived)));
}

#[test]
fn early_refund_refused_then_late_refund_pays_remainder_only() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2, 3]);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    s.client
        .submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));

    let err = s.client.try_refund(&s.sponsor, &batch);
    assert_eq!(err, Err(Ok(Error::EarlyRefund)));

    s.env.ledger().set_timestamp(NOW + 86_401);
    let refunded = s.client.refund(&s.sponsor, &batch);
    assert_eq!(refunded, 2 * PRICE);
    // Lab keeps the sealed payment. Sponsor got only the remainder back.
    assert_eq!(token_balance(&s, &s.lab), PRICE);
    assert_eq!(token_balance(&s, &s.sponsor), 10_000_000_000 - PRICE);

    let err = s.client.try_refund(&s.sponsor, &batch);
    assert_eq!(err, Err(Ok(Error::NothingToRefund)));
}

#[test]
fn refund_wrong_sponsor_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    s.env.ledger().set_timestamp(NOW + 86_401);
    let err = s.client.try_refund(&s.lab, &batch);
    assert_eq!(err, Err(Ok(Error::WrongSponsor)));
    let err = s.client.try_refund(&s.wrong_lab, &batch);
    assert_eq!(err, Err(Ok(Error::WrongSponsor)));
}

#[test]
fn late_receipt_and_result_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2]);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    s.env.ledger().set_timestamp(NOW + 86_401);
    let err =
        s.client
            .try_submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));
    assert_eq!(err, Err(Ok(Error::BatchExpired)));
    let err = s.client.try_anchor_receipt(
        &s.lab,
        &batch,
        &hash(&s.env, 2),
        &hash(&s.env, 102),
    );
    assert_eq!(err, Err(Ok(Error::BatchExpired)));
    assert_eq!(token_balance(&s, &s.lab), 0);
}

#[test]
fn create_batch_validation() {
    let s = setup();
    let one = samples(&s.env, &[1]);
    // Zero and negative price.
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.lab, &0, &(NOW + 100), &one),
        Err(Ok(Error::InvalidPrice))
    );
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.lab, &-5, &(NOW + 100), &one),
        Err(Ok(Error::InvalidPrice))
    );
    // Price over the hard cap.
    assert_eq!(
        s.client.try_create_batch(
            &s.sponsor,
            &s.lab,
            &(MAX_PRICE + 1),
            &(NOW + 100),
            &one
        ),
        Err(Ok(Error::InvalidPrice))
    );
    // Empty sample set.
    assert_eq!(
        s.client.try_create_batch(
            &s.sponsor,
            &s.lab,
            &PRICE,
            &(NOW + 100),
            &Vec::new(&s.env)
        ),
        Err(Ok(Error::InvalidSampleCount))
    );
    // Lab equals sponsor.
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.sponsor, &PRICE, &(NOW + 100), &one),
        Err(Ok(Error::LabEqualsSponsor))
    );
    // Deadline in the past, and deadline too far out.
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.lab, &PRICE, &NOW, &one),
        Err(Ok(Error::InvalidDeadline))
    );
    assert_eq!(
        s.client.try_create_batch(
            &s.sponsor,
            &s.lab,
            &PRICE,
            &(NOW + MAX_DEADLINE_SPAN + 1),
            &one
        ),
        Err(Ok(Error::InvalidDeadline))
    );
    // Duplicate sample inside one batch.
    assert_eq!(
        s.client.try_create_batch(
            &s.sponsor,
            &s.lab,
            &PRICE,
            &(NOW + 100),
            &samples(&s.env, &[1, 1])
        ),
        Err(Ok(Error::DuplicateSample))
    );
    // Zero sample hash.
    let zero = vec![&s.env, BytesN::from_array(&s.env, &[0u8; 32])];
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.lab, &PRICE, &(NOW + 100), &zero),
        Err(Ok(Error::ZeroHash))
    );
    // No batch was created by any refused call, and no money moved.
    assert_eq!(s.client.stats().batches, 0);
    assert_eq!(token_balance(&s, &s.sponsor), 10_000_000_000);
}

#[test]
fn over_max_samples_refused() {
    let s = setup();
    let mut many = Vec::new(&s.env);
    for i in 0..(MAX_SAMPLES + 1) {
        many.push_back(hash(&s.env, (i % 250 + 1) as u8));
    }
    // Note: seeds repeat after 250, count check fires before duplicate check.
    assert_eq!(
        s.client
            .try_create_batch(&s.sponsor, &s.lab, &PRICE, &(NOW + 100), &many),
        Err(Ok(Error::InvalidSampleCount))
    );
}

#[test]
fn unfunded_batch_cannot_exist() {
    let s = setup();
    // Sponsor holds 1,000 XLM. A batch needing more must fail in full.
    let huge_price: i128 = 20_000_000_000; // 2,000 XLM
    let result = s.client.try_create_batch(
        &s.sponsor,
        &s.lab,
        &huge_price,
        &(NOW + 100),
        &samples(&s.env, &[1]),
    );
    assert!(result.is_err());
    assert_eq!(s.client.stats().batches, 0);
    assert!(s.client.get_batch(&1).is_none());
    assert_eq!(token_balance(&s, &s.sponsor), 10_000_000_000);
}

#[test]
fn zero_receipt_and_result_hash_refused() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    let zero = BytesN::from_array(&s.env, &[0u8; 32]);
    assert_eq!(
        s.client
            .try_anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &zero),
        Err(Ok(Error::ZeroHash))
    );
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    assert_eq!(
        s.client
            .try_submit_result(&s.lab, &batch, &hash(&s.env, 1), &zero),
        Err(Ok(Error::ZeroHash))
    );
}

#[test]
fn unknown_batch_refused_everywhere() {
    let s = setup();
    assert_eq!(
        s.client.try_anchor_receipt(
            &s.lab,
            &99,
            &hash(&s.env, 1),
            &hash(&s.env, 101)
        ),
        Err(Ok(Error::BatchNotFound))
    );
    assert_eq!(
        s.client
            .try_submit_result(&s.lab, &99, &hash(&s.env, 1), &hash(&s.env, 201)),
        Err(Ok(Error::BatchNotFound))
    );
    assert_eq!(
        s.client.try_refund(&s.sponsor, &99),
        Err(Ok(Error::BatchNotFound))
    );
    assert!(s.client.get_batch(&99).is_none());
    assert!(s.client.get_sample(&99, &hash(&s.env, 1)).is_none());
}

#[test]
fn sample_view_tracks_state() {
    let s = setup();
    let batch = make_batch(&s, &[1]);
    let view = s.client.get_sample(&batch, &hash(&s.env, 1)).unwrap();
    assert_eq!(view.state, STATE_REGISTERED);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    let view = s.client.get_sample(&batch, &hash(&s.env, 1)).unwrap();
    assert_eq!(view.state, STATE_RECEIVED);
    assert_eq!(view.receipt_hash, hash(&s.env, 101));
    s.client
        .submit_result(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 201));
    let view = s.client.get_sample(&batch, &hash(&s.env, 1)).unwrap();
    assert_eq!(view.state, STATE_PAID);
    assert_eq!(view.result_hash, hash(&s.env, 201));
    assert!(view.paid_at >= view.received_at);
}

#[test]
fn released_never_exceeds_escrow_across_partial_batch() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2]);
    for seed in [1u8, 2] {
        s.client.anchor_receipt(
            &s.lab,
            &batch,
            &hash(&s.env, seed),
            &hash(&s.env, 100 + seed),
        );
        s.client.submit_result(
            &s.lab,
            &batch,
            &hash(&s.env, seed),
            &hash(&s.env, 200 + seed),
        );
    }
    let view = s.client.get_batch(&batch).unwrap();
    assert_eq!(view.released, view.escrow_total);
    // Fully released batch has nothing to refund even after deadline.
    s.env.ledger().set_timestamp(NOW + 86_401);
    assert_eq!(
        s.client.try_refund(&s.sponsor, &batch),
        Err(Ok(Error::NothingToRefund))
    );
}

#[test]
fn deadline_boundary_is_exact() {
    let s = setup();
    let batch = make_batch(&s, &[1, 2]);
    // At the deadline itself, receipt and result still land.
    s.env.ledger().set_timestamp(NOW + 86_400);
    s.client
        .anchor_receipt(&s.lab, &batch, &hash(&s.env, 1), &hash(&s.env, 101));
    let paid = s.client.submit_result(
        &s.lab,
        &batch,
        &hash(&s.env, 1),
        &hash(&s.env, 201),
    );
    assert_eq!(paid, PRICE);
    // At the deadline itself, refund is still early. No overlap window
    // where both lab payment and sponsor refund can take the same coin.
    assert_eq!(
        s.client.try_refund(&s.sponsor, &batch),
        Err(Ok(Error::EarlyRefund))
    );
    // One second later, lab work is refused and refund opens.
    s.env.ledger().set_timestamp(NOW + 86_401);
    assert_eq!(
        s.client.try_anchor_receipt(
            &s.lab,
            &batch,
            &hash(&s.env, 2),
            &hash(&s.env, 102)
        ),
        Err(Ok(Error::BatchExpired))
    );
    assert_eq!(s.client.refund(&s.sponsor, &batch), PRICE);
}

#[test]
fn max_samples_batch_escrows_in_full() {
    let s = setup();
    let mut many = Vec::new(&s.env);
    for i in 1..=100u8 {
        many.push_back(hash(&s.env, i));
    }
    let batch = s
        .client
        .create_batch(&s.sponsor, &s.lab, &PRICE, &(NOW + 100), &many);
    let view = s.client.get_batch(&batch).unwrap();
    assert_eq!(view.sample_count, 100);
    assert_eq!(view.escrow_total, 100 * PRICE);
    assert_eq!(
        token_balance(&s, &s.sponsor),
        10_000_000_000 - 100 * PRICE
    );
}

#[test]
fn accounting_holds_across_batches_and_refund() {
    let s = setup();
    let first = make_batch(&s, &[1, 2]);
    let second = make_batch(&s, &[3, 4, 5]);
    s.client
        .anchor_receipt(&s.lab, &first, &hash(&s.env, 1), &hash(&s.env, 101));
    s.client
        .submit_result(&s.lab, &first, &hash(&s.env, 1), &hash(&s.env, 201));
    s.client
        .anchor_receipt(&s.lab, &second, &hash(&s.env, 3), &hash(&s.env, 103));
    s.client
        .submit_result(&s.lab, &second, &hash(&s.env, 3), &hash(&s.env, 203));
    s.client
        .anchor_receipt(&s.lab, &second, &hash(&s.env, 4), &hash(&s.env, 104));
    s.client
        .submit_result(&s.lab, &second, &hash(&s.env, 4), &hash(&s.env, 204));

    s.env.ledger().set_timestamp(NOW + 86_401);
    // First batch: 1 of 2 paid, refund is exactly one price.
    assert_eq!(s.client.refund(&s.sponsor, &first), PRICE);
    // Second batch: 2 of 3 paid, refund is exactly one price.
    assert_eq!(s.client.refund(&s.sponsor, &second), PRICE);

    let stats = s.client.stats();
    assert_eq!(stats.batches, 2);
    assert_eq!(stats.samples_registered, 5);
    assert_eq!(stats.receipts, 3);
    assert_eq!(stats.paid, 3);
    assert_eq!(stats.released_total, 3 * PRICE);
    assert_eq!(stats.refunded_total, 2 * PRICE);
    // Every escrowed coin is accounted for: released plus refunded
    // equals total escrow, nothing trapped, nothing invented.
    assert_eq!(
        stats.released_total + stats.refunded_total,
        5 * PRICE
    );
    assert_eq!(token_balance(&s, &s.lab), 3 * PRICE);
    assert_eq!(token_balance(&s, &s.sponsor), 10_000_000_000 - 3 * PRICE);
}
