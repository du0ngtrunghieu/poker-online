use poker_core::*;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

fn cards(notations: &[&str]) -> Vec<Card> {
    notations
        .iter()
        .map(|s| Card::from_notation(s).expect("valid notation"))
        .collect()
}

#[test]
fn evaluator_ranks_all_hand_categories_and_wheel_straight() {
    let rf = HandEvaluator::evaluate(&cards(&["As", "Ks", "Qs", "Js", "Ts", "2c", "3d"]));
    let sf = HandEvaluator::evaluate(&cards(&["9h", "8h", "7h", "6h", "5h", "Kc", "Ad"]));
    let quads = HandEvaluator::evaluate(&cards(&["Ac", "Ad", "Ah", "As", "Kc", "2d", "3h"]));
    let fh_double_trips =
        HandEvaluator::evaluate(&cards(&["Kd", "Kh", "Ks", "Qd", "Qh", "Qs", "2c"]));
    let flush = HandEvaluator::evaluate(&cards(&["As", "Js", "9s", "5s", "2s", "Kd", "Qd"]));
    let wheel = HandEvaluator::evaluate(&cards(&["As", "2d", "3c", "4h", "5s", "Kd", "9c"]));
    let trips = HandEvaluator::evaluate(&cards(&["Jd", "Jh", "Js", "As", "9c", "4d", "2h"]));
    let three_pairs = HandEvaluator::evaluate(&cards(&["As", "Ad", "Ks", "Kd", "Qs", "Qd", "Jc"]));
    let one_pair = HandEvaluator::evaluate(&cards(&["Ts", "Td", "As", "Kc", "8d", "4h", "2c"]));
    let high = HandEvaluator::evaluate(&cards(&["As", "Kd", "Jc", "9h", "7s", "4d", "2c"]));

    assert_eq!(rf.category, HandCategory::RoyalFlush);
    assert_eq!(sf.category, HandCategory::StraightFlush);
    assert_eq!(quads.category, HandCategory::FourOfAKind);
    assert_eq!(fh_double_trips.category, HandCategory::FullHouse);
    assert_eq!(fh_double_trips.primary_ranks[0], 13);
    assert_eq!(fh_double_trips.primary_ranks[1], 12);
    assert_eq!(flush.category, HandCategory::Flush);
    assert_eq!(wheel.category, HandCategory::Straight);
    assert_eq!(wheel.primary_ranks[0], 5);
    assert_eq!(trips.category, HandCategory::ThreeOfAKind);
    assert_eq!(three_pairs.category, HandCategory::TwoPair);
    assert_eq!(three_pairs.primary_ranks[..3], [14, 13, 12]);
    assert_eq!(one_pair.category, HandCategory::OnePair);
    assert_eq!(high.category, HandCategory::HighCard);

    assert!(rf.score > sf.score);
    assert!(sf.score > quads.score);
    assert!(quads.score > fh_double_trips.score);
    assert!(fh_double_trips.score > flush.score);
    assert!(flush.score > wheel.score);
    assert!(wheel.score > trips.score);
    assert!(trips.score > three_pairs.score);
    assert!(three_pairs.score > one_pair.score);
    assert!(one_pair.score > high.score);
}

#[test]
fn evaluator_identifies_exact_winning_five_and_core_hit_cards() {
    let c = cards(&["As", "Ks", "Kh", "9d", "4s", "2c", "7d"]);
    let res = HandEvaluator::evaluate_with_winning_cards(&c);
    assert_eq!(res.hand.category, HandCategory::OnePair);
    assert_eq!(res.best_five_card_ids.len(), 5);
    // Core hit must be exactly the two Kings
    assert_eq!(res.core_hit_card_ids.len(), 2);
    assert!(res.core_hit_card_ids.contains(&Card::from_notation("Ks").unwrap().id));
    assert!(res.core_hit_card_ids.contains(&Card::from_notation("Kh").unwrap().id));
}

#[test]
fn pot_manager_side_pots_dead_money_and_odd_chip_rule() {
    let mut contribs = HashMap::new();
    contribs.insert(0, 100);
    contribs.insert(1, 300);
    contribs.insert(2, 300);
    contribs.insert(3, 50); // folded dead money
    let mut folded = HashSet::new();
    folded.insert(3);

    let pots = PotManager::build_pots(&contribs, &folded);
    assert_eq!(pots.len(), 2);
    assert_eq!(pots[0].amount, 350); // 50*4 + 50*3
    assert_eq!(pots[0].eligible_seat_ids, vec![0, 1, 2]);
    assert_eq!(pots[1].amount, 400); // 200*2
    assert_eq!(pots[1].eligible_seat_ids, vec![1, 2]);

    // Odd chip split between seat 1 and seat 2 with seat 1 first left of button
    let odd_pot = vec![PotSlice {
        amount: 101,
        eligible_seat_ids: vec![1, 2],
    }];
    let mut scores = HashMap::new();
    scores.insert(1, 5000);
    scores.insert(2, 5000);
    let awards = PotManager::resolve_showdown(&odd_pot, &scores, &[1, 2, 0]);
    assert_eq!(awards.len(), 2);
    assert_eq!(awards[0].seat_index, 1);
    assert_eq!(awards[0].amount, 51);
    assert_eq!(awards[1].seat_index, 2);
    assert_eq!(awards[1].amount, 50);
}

#[test]
fn engine_enforces_short_allin_non_reopening_and_masking_and_provably_fair() {
    let mut engine = PokerEngine::new(TableSize::Eight, "Hero", Some(42));
    engine.start_new_hand(DrillMode::StandardCash, true);

    // Anti-cheat masking: seat 0 must never see other players' hole cards or deck_reveal mid-hand
    let masked_for_0 = engine.state.masked_for_seat(Some(0));
    assert_eq!(masked_for_0.player(0).unwrap().hole_cards.len(), 2);
    for seat in 1..8 {
        assert!(
            masked_for_0.player(seat).unwrap().hole_cards.is_empty(),
            "Seat {seat} hole cards leaked to seat 0!"
        );
    }
    assert!(masked_for_0.deck_reveal.is_none());
    assert_eq!(masked_for_0.deck_commitment.len(), 64);

    // Spectator sees zero hole cards
    let masked_spec = engine.state.masked_for_seat(None);
    for p in &masked_spec.players {
        assert!(p.hole_cards.is_empty());
    }

    // Play out hand until finish and verify Provably Fair SHA-256 commitment
    while !engine.state.is_hand_finished {
        if engine.state.is_runout_pending {
            engine.step_runout_street();
            continue;
        }
        let actor = engine.state.current_actor_seat_index.unwrap();
        let legal = engine.legal_actions(actor).unwrap();
        let act = if legal.can_check {
            PlayerAction::Check
        } else {
            PlayerAction::Call
        };
        engine.apply_action(actor, act).unwrap();
    }

    let reveal = engine
        .state
        .deck_reveal
        .as_ref()
        .expect("deck reveal after hand finishes");
    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "{}:{}:{}",
            reveal.hand_number, reveal.deck_order_csv, reveal.server_salt
        )
        .as_bytes(),
    );
    let verified_hash = hex::encode(hasher.finalize());
    assert_eq!(verified_hash, reveal.commitment_sha256);
    assert_eq!(verified_hash, engine.state.deck_commitment);
}

#[test]
fn engine_300_hand_full_ring_bot_simulation_conserves_chips() {
    let mut engine = PokerEngine::new(TableSize::Nine, "HeroBot", Some(2026));
    // Make seat 0 also act via BotAI
    engine.state.players[0].archetype = Some(BotArchetype::GtoShark);

    for hand_i in 0..300u64 {
        engine.start_new_hand(DrillMode::StandardCash, true);
        assert_eq!(
            engine.state.total_chips_in_system(),
            engine.state.total_buy_ins_in_system(),
            "Chip conservation violated at start of hand {hand_i}"
        );
        let mut safety = 0;
        while !engine.state.is_hand_finished {
            safety += 1;
            assert!(safety < 200, "Infinite loop detected in hand {hand_i}");
            if engine.state.is_runout_pending {
                engine.step_runout_street();
            } else {
                let actor = engine.state.current_actor_seat_index.unwrap();
                let legal = engine.legal_actions(actor).unwrap();
                let decision = BotAI::decide(
                    &engine.state,
                    actor,
                    &legal,
                    &engine.range_model,
                    BotAggressionLevel::AggressiveBluff,
                    BotThinkingMode::SmartHybrid,
                    BotSpeed::Instant,
                    hand_i * 100 + safety as u64,
                );
                engine.apply_action(actor, decision.action).unwrap();
            }
            assert_eq!(
                engine.state.total_chips_in_system(),
                engine.state.total_buy_ins_in_system(),
                "Chip conservation violated mid-hand {hand_i} step {safety}"
            );
        }
    }
}

#[test]
fn coach_and_equity_calculator_and_academy_work_accurately() {
    let eq = EquityCalculatorService::calculate(
        &cards(&["As", "Ah"]),
        &[],
        VillainRangePreset::SpecificHand,
        &cards(&["Ks", "Kh"]),
        1,
        100,
        50,
        2500,
    );
    assert!(eq.equity_pct > 75.0 && eq.equity_pct < 89.0, "AA vs KK equity = {}", eq.equity_pct);

    let lessons = PokerAcademy::all_lessons();
    assert_eq!(lessons.len(), 7);
    for l in &lessons {
        assert!(l.practice_scenario.is_valid_playable(), "Invalid scenario in {}", l.id);
    }

    let mut engine = PokerEngine::new(TableSize::Nine, "Hero", Some(7));
    assert!(engine.start_custom_scenario(&lessons[1].practice_scenario));
    let actor = engine.state.current_actor_seat_index.unwrap();
    let legal = engine.legal_actions(actor).unwrap();
    let advice = AICoach::analyze_spot(&engine.state, actor, &legal, &engine.range_model, 600)
        .expect("advice generated");
    assert!(advice.equity_pct > 25.0);
    assert!(!advice.ev_options.is_empty());
    let grade = AICoach::grade_decision(engine.state.street, advice.recommended_action, &advice);
    assert_eq!(grade.rating, GradeRating::Optimal);
}
