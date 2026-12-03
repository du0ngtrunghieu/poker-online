use crate::board::{BoardAnalyzer, MadeHandDetail};
use crate::card::{Rank, SeededRng};
use crate::engine::GameState;
use crate::equity::EquityEngine;
use crate::models::{
    BotAggressionLevel, BotArchetype, BotSpeed, BotThinkingMode, LegalActions, Player,
    PlayerAction, Street,
};
use crate::opponent_model::OpponentRangeModel;
use crate::position::Position;
use crate::ranges::{CanonicalHand, PreflopGtoRec, PreflopRanges};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotDecision {
    pub action: PlayerAction,
    pub drama_note: Option<String>,
    pub delay_ms: u64,
    pub reasoning: String,
}

pub struct BotAI;

impl BotAI {
    pub fn round_to_5(v: i64) -> i64 {
        (((v + 2) / 5) * 5).max(5)
    }

    pub fn decide(
        state: &GameState,
        seat_index: usize,
        legal: &LegalActions,
        range_model: &OpponentRangeModel,
        aggression: BotAggressionLevel,
        thinking_mode: BotThinkingMode,
        speed: BotSpeed,
        seed: u64,
    ) -> BotDecision {
        let mut rng = SeededRng::new(
            seed ^ (state.hand_number.wrapping_mul(0x9E3779B97F4A7C15))
                ^ ((seat_index as u64 + 1) * 1337)
                ^ ((state.action_seq + 1) * 7919),
        );
        let Some(bot) = state.player(seat_index) else {
            return BotDecision {
                action: if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Fold
                },
                drama_note: None,
                delay_ms: 350,
                reasoning: "Fallback".into(),
            };
        };

        let archetype = bot.archetype.unwrap_or(BotArchetype::Tag);
        let (action, reasoning, drama_note) = if state.street == Street::Preflop {
            Self::decide_preflop(state, bot, archetype, legal, aggression, &mut rng)
        } else {
            Self::decide_postflop(
                state,
                bot,
                archetype,
                legal,
                range_model,
                aggression,
                thinking_mode,
                &mut rng,
            )
        };

        let mult = speed.speed_multiplier();
        let base_s = match action {
            PlayerAction::Fold => 0.25 + rng.next_f64() * 0.20,
            PlayerAction::Check | PlayerAction::Call => 0.45 + rng.next_f64() * 0.40,
            PlayerAction::Bet(_) | PlayerAction::Raise(_) | PlayerAction::AllIn => {
                let extra = if thinking_mode == BotThinkingMode::FullProAI {
                    0.25 + rng.next_f64() * 0.30
                } else {
                    0.0
                };
                0.68 + rng.next_f64() * 0.50 + extra
            }
        };
        let delay_ms = ((base_s * mult) * 1000.0).round().clamp(40.0, 2500.0) as u64;

        BotDecision {
            action,
            drama_note: if thinking_mode == BotThinkingMode::FastHeuristic {
                None
            } else {
                drama_note
            },
            delay_ms,
            reasoning,
        }
    }

    fn decide_preflop(
        state: &GameState,
        bot: &Player,
        archetype: BotArchetype,
        legal: &LegalActions,
        aggression: BotAggressionLevel,
        rng: &mut SeededRng,
    ) -> (PlayerAction, String, Option<String>) {
        let Some(hand) = CanonicalHand::from_cards(&bot.hole_cards) else {
            return (PlayerAction::Fold, "No hole cards".into(), None);
        };
        let profile = archetype.profile();
        let bluff_mult = aggression.bluff_multiplier();
        let score = hand.power_score();
        let roll = rng.next_f64();

        let eff_stack = state
            .active_non_folded_players()
            .iter()
            .filter(|p| p.seat_index != bot.seat_index)
            .map(|p| p.chips + p.current_street_bet)
            .max()
            .unwrap_or(bot.chips)
            .min(bot.chips + bot.current_street_bet);
        let eff_bb = eff_stack as f64 / state.big_blind as f64;

        let steal_bonus = if matches!(bot.position, Position::Co | Position::Btn | Position::Sb) {
            (bluff_mult - 0.75) * 10.5
        } else {
            0.0
        };
        let eff_score = score + (profile.open_looseness - 1.0) * 13.0 + steal_bonus;

        // Unraised pot
        if state.preflop_raise_count == 0 {
            let limpers = state
                .players
                .iter()
                .filter(|p| {
                    p.is_active_in_hand()
                        && p.seat_index != bot.seat_index
                        && p.seat_index != state.small_blind_seat_index
                        && p.seat_index != state.big_blind_seat_index
                        && p.current_street_bet >= state.big_blind
                })
                .count();
            let adj_score = eff_score - (limpers as f64) * 1.2;
            let threshold = PreflopRanges::rfi_score_threshold(bot.position, state.table_size);

            if eff_bb <= 15.0 && adj_score >= threshold - 3.0 && legal.can_increase_bet() {
                return (
                    PlayerAction::AllIn,
                    "Short-stack push".into(),
                    Some("Tất tay ngắn stack!".into()),
                );
            }
            if limpers == 0
                && roll < profile.limp_tendency
                && (46.0..84.0).contains(&score)
                && (legal.can_check || legal.call_amount <= state.big_blind)
            {
                return (
                    if legal.can_check {
                        PlayerAction::Check
                    } else {
                        PlayerAction::Call
                    },
                    "Limp trap".into(),
                    None,
                );
            }

            if limpers == 0 {
                if adj_score >= threshold && legal.can_increase_bet() {
                    let mult = match (bot.position, archetype) {
                        (Position::Btn, _) => 2.5,
                        (Position::Sb, _) => 3.0,
                        (_, BotArchetype::Lag) => 3.0,
                        _ => 2.5,
                    };
                    let target = Self::round_to_5((mult * state.big_blind as f64).round() as i64)
                        .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                    return (
                        PlayerAction::Raise(target),
                        format!("Open raise {}", hand.code),
                        if archetype == BotArchetype::Lag && roll < 0.25 {
                            Some("Mở áp lực nhẹ thôi...".into())
                        } else {
                            None
                        },
                    );
                } else if legal.can_check {
                    return (PlayerAction::Check, "BB free check".into(), None);
                } else if bot.position == Position::Sb
                    && score >= 45.0
                    && profile.call_down_looseness >= 1.0
                {
                    return (PlayerAction::Call, "Complete SB".into(), None);
                } else {
                    return (PlayerAction::Fold, "Fold weak unopened".into(), None);
                }
            } else {
                let iso_thresh = threshold + (limpers.min(3) as f64) * 1.4;
                if adj_score >= iso_thresh && legal.can_increase_bet() {
                    let target = Self::round_to_5(
                        ((3.2 + limpers as f64) * state.big_blind as f64).round() as i64,
                    )
                    .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                    return (
                        PlayerAction::Raise(target),
                        "Iso-raise limpers".into(),
                        Some("Trừng phạt mấy nhà limp!".into()),
                    );
                } else if legal.can_check {
                    return (PlayerAction::Check, "BB check".into(), None);
                } else if (profile.call_down_looseness >= 1.2 && score >= 42.0)
                    || (hand.is_pair() && legal.call_amount <= state.big_blind)
                {
                    return (PlayerAction::Call, "Over-limp speculative".into(), None);
                } else {
                    return (PlayerAction::Fold, "Fold vs limpers".into(), None);
                }
            }
        }

        // Facing 1 open raise
        if state.preflop_raise_count == 1 {
            let opener_pos = state
                .preflop_aggressor_seat
                .and_then(|s| state.player(s))
                .map(|p| p.position)
                .unwrap_or(Position::Co);
            let opener_is_hero = state
                .preflop_aggressor_seat
                .and_then(|s| state.player(s))
                .map(|p| p.is_human)
                .unwrap_or(false);
            let hero_vpip = state
                .hero()
                .map(|h| if h.hud.hands_played >= 5 { h.hud.vpip_pct() } else { 22.0 })
                .unwrap_or(22.0);
            let hero_adapt = state
                .hero()
                .map(|h| if h.hud.hands_played >= 5 { profile.hero_adapt_weight } else { 0.0 })
                .unwrap_or(0.0);

            let callers = state
                .players
                .iter()
                .filter(|p| {
                    p.is_active_in_hand()
                        && p.seat_index != bot.seat_index
                        && Some(p.seat_index) != state.preflop_aggressor_seat
                        && p.current_street_bet >= state.current_street_bet
                })
                .count();
            let ip = bot.position.is_in_position(opener_pos);
            let open_bb = state.current_street_bet as f64 / state.big_blind as f64;
            let (gto, _) = PreflopRanges::evaluate_vs_open(
                &hand,
                bot.position,
                opener_pos,
                open_bb,
                callers,
                eff_bb,
            );

            let extra_3bet = if opener_is_hero && hero_vpip > 28.0 {
                hero_adapt * 9.0
            } else {
                0.0
            };
            let three_bet_score = score + (profile.three_bet_bias - 1.0) * 12.5 + extra_3bet;

            if legal.can_raise
                && (three_bet_score >= 77.0
                    || (gto != PreflopGtoRec::Fold
                        && roll < (0.50 * profile.three_bet_bias * bluff_mult).min(0.90)
                        && three_bet_score >= 66.0))
            {
                let mult = (if ip { 3.1 } else { 3.8 }) + (callers.min(2) as f64) * 0.65;
                let target = Self::round_to_5((state.current_street_bet as f64 * mult).round() as i64)
                    .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                if eff_bb <= 22.0 || target >= legal.max_bet_or_raise_to {
                    return (
                        PlayerAction::AllIn,
                        "3-Bet Jam".into(),
                        Some("Đẩy hết preflop!".into()),
                    );
                }
                return (
                    PlayerAction::Raise(target),
                    "Value/Merged 3-Bet".into(),
                    if roll < 0.35 {
                        Some("Thử sức 3-bet xem nào!".into())
                    } else {
                        None
                    },
                );
            }

            // Light 3-bet / squeeze bluff
            let is_light_3bet = !matches!(archetype, BotArchetype::Nit | BotArchetype::CallingStation)
                && ((hand.suited && hand.high == Rank::Ace && (hand.low as u8) <= 9)
                    || (hand.suited && hand.gap() <= 2 && (hand.low as u8) >= 4)
                    || (hand.suited && hand.high == Rank::King && (hand.low as u8) <= 9)
                    || (matches!(bot.position, Position::Co | Position::Btn)
                        && matches!(hand.code.as_str(), "A9o" | "ATo" | "KJo")));
            if legal.can_raise
                && is_light_3bet
                && roll
                    < (profile.bluff_frequency
                        * bluff_mult
                        * if callers > 0 { 1.30 } else { 1.08 })
                        .min(0.85)
            {
                let mult = (if ip { 3.2 } else { 3.9 }) + (callers.min(2) as f64) * 0.65;
                let target = Self::round_to_5((state.current_street_bet as f64 * mult).round() as i64)
                    .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                return (
                    PlayerAction::Raise(target),
                    "Light 3-Bet / Squeeze".into(),
                    Some("Squeeze cướp pot đây!".into()),
                );
            }

            if gto == PreflopGtoRec::Call
                || (score + (profile.call_down_looseness - 1.0) * 14.0 >= 60.0
                    && legal.call_amount <= (bot.chips as f64 * 0.14) as i64)
            {
                return (PlayerAction::Call, "Defend vs open".into(), None);
            }
            return (PlayerAction::Fold, "Fold vs open".into(), None);
        }

        // Facing 3-Bet
        if state.preflop_raise_count == 2 {
            let bluff_4bet = matches!(hand.code.as_str(), "A5s" | "A4s" | "A3s" | "KQs" | "KJs" | "AJo")
                && matches!(
                    archetype,
                    BotArchetype::GtoShark | BotArchetype::Lag | BotArchetype::Tricky | BotArchetype::Tag
                )
                && roll < (0.48 * bluff_mult).min(0.75);
            if legal.can_raise
                && (score >= 89.0
                    || (archetype == BotArchetype::Lag && score >= 82.0 && roll < 0.72 * bluff_mult)
                    || bluff_4bet)
            {
                if eff_bb <= 45.0 {
                    return (
                        PlayerAction::AllIn,
                        "4-Bet Jam".into(),
                        Some("Không ngại đâu, All-in!".into()),
                    );
                }
                let target = Self::round_to_5((state.current_street_bet as f64 * 2.45).round() as i64)
                    .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                return (
                    PlayerAction::Raise(target),
                    "4-Bet".into(),
                    Some("4-bet áp đảo luôn!".into()),
                );
            }
            if score >= 75.0 - (profile.call_down_looseness - 1.0) * 10.0
                && legal.call_amount <= (bot.chips as f64 * 0.25) as i64
            {
                return (PlayerAction::Call, "Call 3-Bet".into(), None);
            }
            return (PlayerAction::Fold, "Fold to 3-Bet".into(), None);
        }

        // Facing 4-Bet+
        if score >= 95.0 && legal.can_raise {
            (
                PlayerAction::AllIn,
                "5-Bet All-in premium".into(),
                Some("Hàng nóng, tất tay!".into()),
            )
        } else if score >= 90.0 && legal.call_amount <= (bot.chips as f64 * 0.35) as i64 {
            (PlayerAction::Call, "Call 4-Bet+".into(), None)
        } else {
            (PlayerAction::Fold, "Fold to 4-Bet+".into(), None)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn decide_postflop(
        state: &GameState,
        bot: &Player,
        archetype: BotArchetype,
        legal: &LegalActions,
        range_model: &OpponentRangeModel,
        aggression: BotAggressionLevel,
        thinking_mode: BotThinkingMode,
        rng: &mut SeededRng,
    ) -> (PlayerAction, String, Option<String>) {
        let profile = archetype.profile();
        let bluff_mult = aggression.bluff_multiplier();
        let roll = rng.next_f64();

        let board = &state.community_cards;
        let texture = BoardAnalyzer::analyze_board(board);
        let made = BoardAnalyzer::classify_made_hand(&bot.hole_cards, board);
        let draws = BoardAnalyzer::analyze_draws(&bot.hole_cards, board, made);

        let active_opps: Vec<&Player> = state
            .active_non_folded_players()
            .into_iter()
            .filter(|p| p.seat_index != bot.seat_index)
            .collect();
        let opp_count = active_opps.len().max(1);
        let is_multiway = opp_count >= 2;
        let ip = active_opps
            .iter()
            .all(|o| bot.position.is_in_position(o.position));

        let mut dead = bot.hole_cards.clone();
        dead.extend_from_slice(board);
        let opp_ranges: Vec<_> = active_opps
            .iter()
            .map(|o| range_model.weighted_combos(o.seat_index, &dead))
            .collect();
        let mc_iters = if thinking_mode == BotThinkingMode::FullProAI {
            550
        } else {
            420
        };
        let eq = EquityEngine::estimate_equity(
            &bot.hole_cards,
            board,
            opp_count,
            &opp_ranges,
            mc_iters,
            rng.next_u64(),
        )
        .equity;

        let pot = state.total_pot().max(state.big_blind);
        let eff_stack = active_opps
            .iter()
            .map(|o| o.chips)
            .max()
            .unwrap_or(bot.chips)
            .min(bot.chips);
        let spr = eff_stack as f64 / pot as f64;

        let hero_hud = state.hero().map(|h| &h.hud);
        let hero_hands = hero_hud.map(|h| h.hands_played).unwrap_or(0);
        let hero_is_station = hero_hands >= 5
            && hero_hud.map(|h| h.wtsd_pct() > 38.0 && h.aggression_factor() < 1.8).unwrap_or(false);
        let hero_is_maniac = hero_hands >= 5
            && hero_hud.map(|h| h.aggression_factor() > 4.0).unwrap_or(false);
        let hero_overfolds_cbet = hero_hands >= 5
            && hero_hud.map(|h| h.fold_to_cbet_pct() > 52.0).unwrap_or(false);
        let hero_is_passive = hero_hands >= 5
            && hero_hud.map(|h| h.aggression_factor() < 1.5).unwrap_or(false);

        let board_max = board.iter().map(|c| c.rank as u8).max().unwrap_or(0);
        let has_nut_flush_blocker = crate::card::Suit::ALL.iter().any(|&s| {
            let b_cnt = board.iter().filter(|c| c.suit == s).count();
            b_cnt >= 3
                && bot
                    .hole_cards
                    .iter()
                    .any(|c| c.suit == s && matches!(c.rank, Rank::Ace | Rank::King))
        });
        let has_strong_blocker = has_nut_flush_blocker
            || bot
                .hole_cards
                .iter()
                .any(|c| c.rank == Rank::Ace || (c.rank as u8) >= board_max);

        let to_call = legal.call_amount;

        // Facing a bet
        if to_call > 0 {
            let pot_odds = to_call as f64 / (pot + to_call) as f64;
            let implied = if state.street < Street::River && draws.estimated_outs >= 8 && spr >= 2.5
            {
                0.08
            } else {
                0.0
            };
            let eff_eq = (eq + implied).min(0.99);

            let raise_to = |frac: f64| -> i64 {
                let target = state.current_street_bet
                    + Self::round_to_5(((pot + to_call) as f64 * frac).round() as i64);
                target.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to)
            };

            // Monster (Set+)
            if made >= MadeHandDetail::Set {
                if texture.wetness < 0.35 && roll < profile.slowplay_prob && state.street < Street::River {
                    return (
                        PlayerAction::Call,
                        "Slowplay monster on dry board".into(),
                        Some("Gài bẫy nhẹ nhàng...".into()),
                    );
                }
                if legal.can_raise {
                    let t = raise_to(0.85);
                    return (
                        if t >= legal.max_bet_or_raise_to {
                            PlayerAction::AllIn
                        } else {
                            PlayerAction::Raise(t)
                        },
                        "Value raise monster".into(),
                        Some("Lên giá luôn, bài quá đẹp!".into()),
                    );
                }
                return (PlayerAction::Call, "Call monster".into(), None);
            }

            // Strong value
            if (made >= MadeHandDetail::TwoPair
                || (made >= MadeHandDetail::TopPairGoodKicker && eq >= 0.63))
                && legal.can_raise
                && roll < (0.68 + profile.bluff_frequency * 0.28).min(0.92)
            {
                let t = raise_to(0.78);
                return (
                    PlayerAction::Raise(t),
                    "Value raise strong hand".into(),
                    None,
                );
            }

            // Semi-bluff raise / check-raise
            if state.street < Street::River
                && (draws.has_flush_draw
                    || draws.has_oesd
                    || draws.has_gutshot
                    || draws.has_backdoor_flush)
                && opp_count <= 2
                && spr >= 1.1
                && legal.can_raise
                && roll
                    < (profile.bluff_frequency
                        * bluff_mult
                        * if hero_is_station { 0.35 } else { 1.35 })
                        .min(0.90)
            {
                let t = raise_to(0.82);
                return (
                    PlayerAction::Raise(t),
                    "Semi-bluff raise".into(),
                    Some("Tạo áp lực mạnh!".into()),
                );
            }

            // River blocker bluff-raise
            if state.street == Street::River
                && has_strong_blocker
                && made <= MadeHandDetail::MiddlePair
                && legal.can_raise
                && roll < (profile.bluff_frequency * bluff_mult * 0.72).min(0.68)
            {
                let t = raise_to(1.12);
                return (
                    PlayerAction::Raise(t),
                    "River blocker bluff-raise".into(),
                    Some("Có dám call river không?".into()),
                );
            }

            // Flop/Turn pure bluff-raise
            if state.street < Street::River
                && made <= MadeHandDetail::BottomPair
                && (to_call as f64) <= (pot as f64) * 0.80
                && legal.can_raise
                && roll < (profile.bluff_frequency * bluff_mult * 0.68).min(0.65)
            {
                let t = raise_to(0.88);
                return (
                    PlayerAction::Raise(t),
                    "Pure bluff raise".into(),
                    Some("Không tin bài bạn đâu!".into()),
                );
            }

            // Flop IP float
            if state.street == Street::Flop
                && ip
                && opp_count == 1
                && (to_call as f64) <= (pot as f64) * 0.45
                && (draws.overcard_count >= 1 || draws.has_backdoor_flush)
                && roll < (profile.bluff_frequency * bluff_mult * 0.90).min(0.75)
            {
                return (PlayerAction::Call, "Flop IP float".into(), None);
            }

            // Call-down threshold
            let mut req_eq = pot_odds / (profile.call_down_looseness * 0.92).max(0.60);
            if hero_is_maniac {
                req_eq *= 0.80;
            }
            if archetype == BotArchetype::Nit
                && state.street == Street::River
                && (to_call as f64) >= (pot as f64) * 0.65
                && made < MadeHandDetail::TwoPair
            {
                req_eq += 0.14;
            }
            if eff_eq >= req_eq {
                return (PlayerAction::Call, "Call within equity threshold".into(), None);
            }
            return (PlayerAction::Fold, "Fold below equity threshold".into(), None);
        }

        // Checked to bot (to_call == 0)
        let bet_of = |frac: f64| -> i64 {
            Self::round_to_5((pot as f64 * frac).round() as i64)
                .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to)
        };
        let is_pfa = state.preflop_aggressor_seat == Some(bot.seat_index);

        // Slowplay Flop Set on dry board
        if made >= MadeHandDetail::Set
            && state.street == Street::Flop
            && texture.wetness < 0.30
            && roll < profile.slowplay_prob
        {
            return (
                PlayerAction::Check,
                "Slowplay flop set".into(),
                Some("Check ẩn bài...".into()),
            );
        }

        // Value bet
        if legal.can_bet
            && (made >= MadeHandDetail::TwoPair
                || (made >= MadeHandDetail::TopPairGoodKicker && eq >= 0.65)
                || (made >= MadeHandDetail::MiddlePair
                    && !is_multiway
                    && archetype != BotArchetype::CallingStation
                    && eq >= 0.52))
        {
            let frac = if texture.wetness >= 0.60 || is_multiway {
                0.72
            } else if state.street == Street::River && hero_is_station {
                0.88
            } else if state.street == Street::Flop && is_pfa && texture.wetness <= 0.35 {
                0.38
            } else {
                0.62
            };
            return (
                PlayerAction::Bet(bet_of(frac)),
                "Value bet".into(),
                None,
            );
        }

        // Flop C-Bet
        if legal.can_bet && state.street == Street::Flop && is_pfa && opp_count <= 2 {
            let mw_factor = if is_multiway { 0.72 } else { 1.0 };
            let prob = (profile.cbet_frequency
                * bluff_mult
                * if hero_overfolds_cbet { 1.25 } else { 1.02 }
                * mw_factor
                * if texture.wetness <= 0.35 { 1.18 } else { 0.86 }
                * if ip { 1.15 } else { 0.90 })
            .min(0.95);
            if roll < prob {
                let frac = if texture.wetness <= 0.35 { 0.38 } else { 0.65 };
                return (PlayerAction::Bet(bet_of(frac)), "Flop C-Bet".into(), None);
            }
        }

        // Semi-bluff bet
        if legal.can_bet
            && state.street < Street::River
            && (draws.has_flush_draw
                || draws.has_oesd
                || (draws.has_gutshot && draws.overcard_count >= 1))
        {
            let prob =
                (profile.bluff_frequency * bluff_mult * 1.25 * if ip { 1.12 } else { 0.92 })
                    .min(0.92);
            if roll < prob {
                return (
                    PlayerAction::Bet(bet_of(0.68)),
                    "Semi-bluff bet".into(),
                    None,
                );
            }
        }

        // Turn barrel / probe steal
        if legal.can_bet && state.street == Street::Turn && made <= MadeHandDetail::BottomPair {
            let turn_scare = board.get(3).map(|c| c.rank as u8 >= 12).unwrap_or(false);
            let probe_mult = if is_pfa { 1.15 } else { 0.95 };
            let prob = (profile.bluff_frequency
                * bluff_mult
                * probe_mult
                * if turn_scare { 1.12 } else { 0.92 }
                * if is_multiway { 0.55 } else { 1.0 })
            .min(0.88);
            if roll < prob {
                let frac = if is_pfa { 0.72 } else { 0.58 };
                return (
                    PlayerAction::Bet(bet_of(frac)),
                    "Turn barrel / probe".into(),
                    Some("Bắn tiếp vòng Turn!".into()),
                );
            }
        }

        // River triple-barrel / overbet blocker bluff
        if legal.can_bet
            && state.street == Street::River
            && made <= MadeHandDetail::BottomPair
            && !hero_is_station
        {
            let prob = (profile.bluff_frequency
                * bluff_mult
                * if is_pfa { 1.25 } else { 0.95 }
                * if hero_is_passive { 1.20 } else { 1.0 }
                * if has_strong_blocker { 1.45 } else { 0.90 }
                * if is_multiway { 0.45 } else { 1.0 })
            .min(0.88);
            if roll < prob {
                let is_overbet = matches!(
                    archetype,
                    BotArchetype::GtoShark | BotArchetype::Lag | BotArchetype::Tricky
                ) && has_strong_blocker
                    && spr >= 1.2
                    && rng.next_f64() < 0.55;
                let frac = if is_overbet { 1.22 } else { 0.82 };
                return (
                    PlayerAction::Bet(bet_of(frac)),
                    if is_overbet {
                        "River blocker overbet bluff".into()
                    } else {
                        "River bluff".into()
                    },
                    Some("Overbet River xem bản lĩnh nào!".into()),
                );
            }
        }

        (PlayerAction::Check, "Check back / pot control".into(), None)
    }

    pub fn format_quick_bet_presets(
        state: &GameState,
        legal: &LegalActions,
    ) -> Vec<(String, i64)> {
        if !legal.can_increase_bet() {
            return vec![];
        }
        let pot = state.total_pot().max(state.big_blind);
        let raw = if state.street == Street::Preflop {
            vec![
                ("2.5x".to_string(), Self::round_to_5(state.big_blind * 5 / 2)),
                ("3x".to_string(), Self::round_to_5(state.big_blind * 3)),
                ("4x".to_string(), Self::round_to_5(state.big_blind * 4)),
                ("Pot".to_string(), Self::round_to_5(pot + legal.call_amount)),
                ("All-in".to_string(), legal.max_bet_or_raise_to),
            ]
        } else {
            vec![
                ("1/3".to_string(), Self::round_to_5(pot / 3 + state.current_street_bet)),
                ("1/2".to_string(), Self::round_to_5(pot / 2 + state.current_street_bet)),
                ("2/3".to_string(), Self::round_to_5(pot * 2 / 3 + state.current_street_bet)),
                ("Pot".to_string(), Self::round_to_5(pot + state.current_street_bet)),
                ("All-in".to_string(), legal.max_bet_or_raise_to),
            ]
        };
        raw.into_iter()
            .map(|(l, amt)| (l, amt.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to)))
            .collect()
    }
}
