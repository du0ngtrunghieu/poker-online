use crate::board::{BoardAnalyzer, MadeHandDetail};
use crate::bot_ai::BotAI;
use crate::card::PokerCurrency;
use crate::engine::GameState;
use crate::equity::EquityEngine;
use crate::evaluator::HandEvaluator;
use crate::models::{
    BotArchetype, DecisionGrade, GradeRating, LegalActions, PlayerAction, PlayerHudStats, Street,
};
use crate::opponent_model::OpponentRangeModel;
use crate::position::Position;
use crate::ranges::{CanonicalHand, PreflopGtoRec, PreflopRanges};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionEvOption {
    pub id: String,
    pub label: String,
    pub action: PlayerAction,
    pub ev_chips: f64,
    pub ev_bb: f64,
    pub ev_vnd: i64,
    pub is_recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoachAdvice {
    pub spot_title: String,
    pub recommended_action: PlayerAction,
    pub frequency_mix: String,
    pub equity_pct: f64,
    pub pot_odds_pct: f64,
    pub mdf_pct: f64,
    pub spr: f64,
    pub outs_count: u8,
    pub step1_position_context: String,
    pub step2_hand_and_board: String,
    pub step3_math_and_odds: String,
    pub step4_opponent_reads: String,
    pub step5_recommendation_title: String,
    pub step5_recommendation_body: String,
    pub ev_options: Vec<ActionEvOption>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LeakSeverity {
    High,
    Medium,
    Good,
}

impl LeakSeverity {
    pub fn label_vn(self) -> &'static str {
        match self {
            LeakSeverity::High => "Ưu tiên sửa",
            LeakSeverity::Medium => "Cần lưu ý",
            LeakSeverity::Good => "Ổn định",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeakReport {
    pub id: String,
    pub severity: LeakSeverity,
    pub tag: String,
    pub title: String,
    pub detail: String,
    pub fix_tip: String,
}

pub struct AICoach;

impl AICoach {
    pub fn analyze_spot(
        state: &GameState,
        seat_index: usize,
        legal: &LegalActions,
        range_model: &OpponentRangeModel,
        iterations: usize,
    ) -> Option<CoachAdvice> {
        let hero = state.player(seat_index)?;
        if hero.hole_cards.len() < 2 {
            return None;
        }
        let canon = CanonicalHand::from_cards(&hero.hole_cards)?;
        let active_opps: Vec<_> = state
            .active_non_folded_players()
            .into_iter()
            .filter(|p| p.seat_index != seat_index)
            .collect();
        let opp_count = active_opps.len().max(1);
        let is_multiway = opp_count >= 2;
        let ip = active_opps
            .iter()
            .all(|o| hero.position.is_in_position(o.position));

        let pot = state.total_pot().max(state.big_blind);
        let to_call = legal.call_amount;
        let pot_odds_pct = if to_call > 0 {
            (to_call as f64 / (pot + to_call) as f64) * 100.0
        } else {
            0.0
        };
        let mdf_pct = if to_call > 0 {
            (pot as f64 / (pot + to_call) as f64) * 100.0
        } else {
            100.0
        };
        let max_opp_chips = active_opps.iter().map(|o| o.chips).max().unwrap_or(hero.chips);
        let eff_stack = hero.chips.min(max_opp_chips);
        let spr = eff_stack as f64 / pot as f64;
        let eff_bb = (eff_stack + hero.current_street_bet) as f64 / state.big_blind as f64;

        let mut dead = hero.hole_cards.clone();
        dead.extend_from_slice(&state.community_cards);
        let opp_ranges: Vec<_> = active_opps
            .iter()
            .map(|o| range_model.weighted_combos(o.seat_index, &dead))
            .collect();
        let eq_res = EquityEngine::estimate_equity(
            &hero.hole_cards,
            &state.community_cards,
            opp_count,
            &opp_ranges,
            iterations,
            state.hand_number.wrapping_mul(6364136223846793005) ^ (seat_index as u64 + 17),
        );
        let eq = eq_res.equity;
        let eq_pct = eq * 100.0;

        let step1 = format!(
            "Vị trí: {} — {}. Tình huống: {} ({} nhà trong pot). Bạn đang {} vị trí ({}). Pot hiện tại: {} ({}). Stack hiệu dụng: {} ({}) · SPR = {:.1}.",
            hero.position.short_name(),
            hero.position.vietnamese_description(),
            if is_multiway { "Multiway" } else { "Heads-Up" },
            opp_count + 1,
            if ip { "có" } else { "bất lợi" },
            if ip { "IP — hành động sau" } else { "OOP — hành động trước" },
            PokerCurrency::format_dual(pot, false),
            PokerCurrency::format_bb(pot, false),
            PokerCurrency::format_dual(eff_stack, false),
            PokerCurrency::format_bb(eff_stack, false),
            spr
        );

        let step4 = if active_opps.is_empty() {
            "Không còn đối thủ hoạt động.".to_string()
        } else {
            active_opps
                .iter()
                .take(3)
                .map(|o| range_model.describe_range_vietnamese(o))
                .collect::<Vec<_>>()
                .join("\n")
        };

        let spot_title = if to_call > 0 {
            format!("{} · Đối mặt Bet ${to_call}", state.street.short_name())
        } else {
            format!("{} · Chưa ai Bet", state.street.short_name())
        };

        if state.street == Street::Preflop {
            let score = canon.power_score();
            let step2 = format!(
                "Bài tay: {} (Điểm sức mạnh Preflop: {:.0}/100). Chưa chia mặt Flop.",
                canon.code, score
            );
            let step3 = if to_call > 0 {
                let edge = eq_pct - pot_odds_pct;
                format!(
                    "Equity ước tính vs Range đối thủ: {:.1}%. Pot Odds cần để Call {}: {:.1}% → {} {:.1}% equity.",
                    eq_pct,
                    PokerCurrency::format_dual(to_call, false),
                    pot_odds_pct,
                    if edge >= 0.0 { "Dư +" } else { "Thiếu " },
                    edge.abs()
                )
            } else {
                format!(
                    "Equity ước tính vs Range đối thủ: {:.1}%. Bạn đang có lựa chọn mở pot miễn phí / check.",
                    eq_pct
                )
            };

            let (gto, freq_mix) = if state.preflop_raise_count == 0 {
                let limpers = state
                    .players
                    .iter()
                    .filter(|p| {
                        p.is_active_in_hand()
                            && p.seat_index != seat_index
                            && p.seat_index != state.small_blind_seat_index
                            && p.seat_index != state.big_blind_seat_index
                            && p.current_street_bet >= state.big_blind
                    })
                    .count();
                PreflopRanges::evaluate_unopened_or_limped(
                    &canon,
                    hero.position,
                    state.table_size,
                    limpers,
                    eff_bb,
                )
            } else if state.preflop_raise_count == 1 {
                let opener_pos = state
                    .preflop_aggressor_seat
                    .and_then(|s| state.player(s))
                    .map(|p| p.position)
                    .unwrap_or(Position::Co);
                let callers = state
                    .players
                    .iter()
                    .filter(|p| {
                        p.is_active_in_hand()
                            && p.seat_index != seat_index
                            && Some(p.seat_index) != state.preflop_aggressor_seat
                            && p.current_street_bet >= state.current_street_bet
                    })
                    .count();
                PreflopRanges::evaluate_vs_open(
                    &canon,
                    hero.position,
                    opener_pos,
                    state.current_street_bet as f64 / state.big_blind as f64,
                    callers,
                    eff_bb,
                )
            } else {
                PreflopRanges::evaluate_vs_three_bet(
                    &canon,
                    state.preflop_raise_count,
                    ip,
                    to_call as f64 / state.big_blind as f64,
                    eff_bb,
                )
            };

            let rec_action = match gto {
                PreflopGtoRec::Fold => {
                    if legal.can_check {
                        PlayerAction::Check
                    } else {
                        PlayerAction::Fold
                    }
                }
                PreflopGtoRec::Limp | PreflopGtoRec::Call => {
                    if legal.can_check {
                        PlayerAction::Check
                    } else {
                        PlayerAction::Call
                    }
                }
                PreflopGtoRec::OpenRaise(bb) | PreflopGtoRec::IsoRaise(bb) => {
                    if legal.can_raise {
                        let t = BotAI::round_to_5((bb * state.big_blind as f64).round() as i64)
                            .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                        PlayerAction::Raise(t)
                    } else if legal.can_check {
                        PlayerAction::Check
                    } else {
                        PlayerAction::Call
                    }
                }
                PreflopGtoRec::ThreeBet(mult) | PreflopGtoRec::FourBet(mult) => {
                    if legal.can_raise {
                        let t = BotAI::round_to_5(
                            (state.current_street_bet as f64 * mult).round() as i64,
                        )
                        .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to);
                        PlayerAction::Raise(t)
                    } else {
                        PlayerAction::Call
                    }
                }
                PreflopGtoRec::AllInJam => {
                    if legal.can_increase_bet() {
                        PlayerAction::AllIn
                    } else {
                        PlayerAction::Call
                    }
                }
            };

            let strength_delta = (score - 60.0) * 0.45;
            let fold_ev = 0.0;
            let call_ev = if to_call == 0 {
                (eq * pot as f64).max(1.0)
            } else {
                eq * (pot + to_call) as f64 - (1.0 - eq) * to_call as f64 + strength_delta
            };
            let agg_ev = call_ev
                + strength_delta * 1.4
                + if score < 64.0 && state.preflop_raise_count >= 1 {
                    -18.0
                } else {
                    0.0
                };

            let mut ev_options = Self::build_ev_options(
                state,
                legal,
                rec_action,
                fold_ev,
                call_ev,
                agg_ev,
                match rec_action {
                    PlayerAction::Bet(a) | PlayerAction::Raise(a) => a,
                    _ => legal.min_bet_or_raise_to,
                },
            );
            Self::floor_recommended_ev(&mut ev_options, 2.0);

            let (title, body) = Self::format_recommendation_copy(
                rec_action,
                to_call,
                eq_pct,
                pot_odds_pct,
                &canon.code,
            );

            return Some(CoachAdvice {
                spot_title,
                recommended_action: rec_action,
                frequency_mix: freq_mix.into(),
                equity_pct: eq_pct,
                pot_odds_pct,
                mdf_pct,
                spr,
                outs_count: 0,
                step1_position_context: step1,
                step2_hand_and_board: step2,
                step3_math_and_odds: step3,
                step4_opponent_reads: step4,
                step5_recommendation_title: title,
                step5_recommendation_body: body,
                ev_options,
            });
        }

        // Postflop analysis
        let texture = BoardAnalyzer::analyze_board(&state.community_cards);
        let made = BoardAnalyzer::classify_made_hand(&hero.hole_cards, &state.community_cards);
        let draws = BoardAnalyzer::analyze_draws(&hero.hole_cards, &state.community_cards, made);
        let mut all_cards = hero.hole_cards.clone();
        all_cards.extend_from_slice(&state.community_cards);
        let eval = HandEvaluator::evaluate(&all_cards);
        let rule_2_4 = match state.street {
            Street::Flop => (draws.estimated_outs as u32) * 4,
            Street::Turn => (draws.estimated_outs as u32) * 2,
            _ => 0,
        };

        let board_str = state
            .community_cards
            .iter()
            .map(|c| c.short_name())
            .collect::<Vec<_>>()
            .join(" ");
        let step2 = format!(
            "Sức mạnh hiện tại: {} ({}). Mặt bài ({}): {}. Bài chờ (Draws): {}{}",
            made.vietnamese_label(),
            eval.description,
            board_str,
            texture.summary_vietnamese,
            draws.summary_vietnamese,
            if rule_2_4 > 0 {
                format!(" (Quy tắc 2&4 ≈ {rule_2_4}% cải thiện).")
            } else {
                ".".into()
            }
        );

        let step3 = if to_call > 0 {
            let edge = eq_pct - pot_odds_pct;
            let implied_note = if state.street < Street::River && draws.estimated_outs >= 8 && spr >= 2.5
            {
                format!(" Implied Odds tốt (SPR {:.1}): nếu ra bài chờ có thể ăn thêm pot lớn.", spr)
            } else {
                format!(" MDF tối thiểu: {:.0}%.", mdf_pct)
            };
            format!(
                "Equity ước tính vs Range đối thủ: {:.1}%. Pot Odds cần để Call {}: {:.1}% → {}{:.1}% equity.{}",
                eq_pct,
                PokerCurrency::format_dual(to_call, false),
                pot_odds_pct,
                if edge >= 0.0 { "Dư +" } else { "Thiếu -" },
                edge.abs(),
                implied_note
            )
        } else {
            format!(
                "Equity ước tính vs Range đối thủ: {:.1}%. {} SPR = {:.1}.",
                eq_pct,
                if is_multiway {
                    "Lưu ý Multiway cần chọn lọc value chặt hơn."
                } else {
                    "Heads-up thuận lợi để C-bet / kiểm soát pot."
                },
                spr
            )
        };

        let has_station = active_opps
            .iter()
            .any(|o| o.archetype == Some(BotArchetype::CallingStation));
        let is_pfa = state.preflop_aggressor_seat == Some(seat_index);

        let target_agg_amt = if legal.can_bet {
            let frac = if texture.wetness >= 0.60 || is_multiway {
                0.68
            } else if state.street == Street::Flop && is_pfa && !is_multiway && texture.wetness <= 0.35
            {
                0.33
            } else if state.street == Street::River && has_station {
                0.85
            } else {
                0.60
            };
            BotAI::round_to_5((pot as f64 * frac).round() as i64)
                .clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to)
        } else {
            let target = state.current_street_bet
                + BotAI::round_to_5(((pot + to_call) as f64 * 0.75).round() as i64);
            target.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to)
        };

        let fold_ev = 0.0;
        let call_ev = if to_call == 0 {
            eq * pot as f64
        } else {
            let implied = if state.street < Street::River && draws.estimated_outs >= 8 && spr >= 2.5
            {
                pot as f64 * 0.16
            } else {
                0.0
            };
            eq * (pot + to_call) as f64 - (1.0 - eq) * to_call as f64 + implied
        };

        let base_fe = if has_station {
            0.14
        } else if is_multiway {
            0.22
        } else {
            0.38
        };
        let fe = if made >= MadeHandDetail::TopPairGoodKicker {
            0.22
        } else {
            base_fe
        };
        let called_eq = if made >= MadeHandDetail::TopPairGoodKicker {
            eq
        } else {
            (eq * 0.82).max(0.18)
        };
        let agg_added = (target_agg_amt - hero.current_street_bet).max(0) as f64;
        let agg_ev = fe * pot as f64
            + (1.0 - fe) * (called_eq * (pot as f64 + agg_added + (to_call as f64).max(agg_added)) - agg_added);

        let (rec_action, freq_mix) = if to_call > 0 {
            if made >= MadeHandDetail::TwoPair && legal.can_raise {
                (PlayerAction::Raise(target_agg_amt), "Raise 80% · Call 20%")
            } else if eq_pct + (if draws.estimated_outs >= 8 { 7.0 } else { 0.0 }) >= pot_odds_pct
            {
                (PlayerAction::Call, "Call 80% · Fold 20%")
            } else {
                (PlayerAction::Fold, "Fold 85% · Call 15%")
            }
        } else if legal.can_bet
            && (made >= MadeHandDetail::TopPairGoodKicker
                || (made >= MadeHandDetail::MiddlePair && !is_multiway && eq >= 0.56)
                || (state.street == Street::Flop && is_pfa && !is_multiway && texture.wetness <= 0.35)
                || draws.is_combo_draw)
        {
            (PlayerAction::Bet(target_agg_amt), "Bet 75% · Check 25%")
        } else {
            (PlayerAction::Check, "Check 80% · Bet 20%")
        };

        let mut ev_options = Self::build_ev_options(
            state,
            legal,
            rec_action,
            fold_ev,
            call_ev,
            agg_ev,
            target_agg_amt,
        );
        Self::floor_recommended_ev(&mut ev_options, 1.5);

        let (title, body) = Self::format_recommendation_copy(
            rec_action,
            to_call,
            eq_pct,
            pot_odds_pct,
            made.vietnamese_label(),
        );

        Some(CoachAdvice {
            spot_title,
            recommended_action: rec_action,
            frequency_mix: freq_mix.into(),
            equity_pct: eq_pct,
            pot_odds_pct,
            mdf_pct,
            spr,
            outs_count: draws.estimated_outs,
            step1_position_context: step1,
            step2_hand_and_board: step2,
            step3_math_and_odds: step3,
            step4_opponent_reads: step4,
            step5_recommendation_title: title,
            step5_recommendation_body: body,
            ev_options,
        })
    }

    fn build_ev_options(
        state: &GameState,
        legal: &LegalActions,
        rec: PlayerAction,
        fold_ev: f64,
        call_ev: f64,
        agg_ev: f64,
        target_agg_amt: i64,
    ) -> Vec<ActionEvOption> {
        let mut opts = Vec::new();
        let make = |id: &str, label: String, action: PlayerAction, ev: f64| ActionEvOption {
            id: id.into(),
            label,
            action,
            ev_chips: ev,
            ev_bb: ev / state.big_blind as f64,
            ev_vnd: (ev * PokerCurrency::VND_PER_CHIP as f64).round() as i64,
            is_recommended: Self::is_same_action_bucket(action, rec),
        };
        if legal.can_fold {
            opts.push(make("fold", "Fold (Bỏ bài)".into(), PlayerAction::Fold, fold_ev));
        }
        if legal.can_check {
            opts.push(make("check", "Check".into(), PlayerAction::Check, call_ev));
        } else if legal.call_amount > 0 {
            opts.push(make(
                "call",
                format!("Call {}", PokerCurrency::format_chips(legal.call_amount, false)),
                PlayerAction::Call,
                call_ev,
            ));
        }
        if legal.can_bet {
            opts.push(make(
                "bet",
                format!("Bet {}", PokerCurrency::format_chips(target_agg_amt, false)),
                PlayerAction::Bet(target_agg_amt),
                agg_ev,
            ));
        } else if legal.can_raise {
            opts.push(make(
                "raise",
                format!("Raise {}", PokerCurrency::format_chips(target_agg_amt, false)),
                PlayerAction::Raise(target_agg_amt),
                agg_ev,
            ));
        }
        opts.sort_by(|a, b| {
            b.ev_chips
                .partial_cmp(&a.ev_chips)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        opts
    }

    fn floor_recommended_ev(opts: &mut [ActionEvOption], margin: f64) {
        let max_non_rec = opts
            .iter()
            .filter(|o| !o.is_recommended)
            .map(|o| o.ev_chips)
            .fold(f64::NEG_INFINITY, f64::max);
        if max_non_rec.is_finite() {
            for o in opts.iter_mut() {
                if o.is_recommended && o.ev_chips <= max_non_rec {
                    o.ev_chips = max_non_rec + margin;
                    o.ev_bb = o.ev_chips / PokerCurrency::BIG_BLIND as f64;
                    o.ev_vnd = (o.ev_chips * PokerCurrency::VND_PER_CHIP as f64).round() as i64;
                }
            }
            opts.sort_by(|a, b| {
                b.ev_chips
                    .partial_cmp(&a.ev_chips)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
    }

    fn format_recommendation_copy(
        rec: PlayerAction,
        to_call: i64,
        eq_pct: f64,
        pot_odds_pct: f64,
        hand_label: &str,
    ) -> (String, String) {
        match rec {
            PlayerAction::Fold => (
                "Khuyến nghị: Fold (Kỷ luật bỏ bài)".into(),
                format!(
                    "Equity ({eq_pct:.0}%) thấp hơn Pot Odds ({pot_odds_pct:.1}%), tránh đốt chip vào thế bài -EV."
                ),
            ),
            PlayerAction::Check => (
                "Khuyến nghị: Check (Kiểm soát Pot)".into(),
                format!(
                    "Với {hand_label} ({eq_pct:.0}% equity), check giữ pot gọn và bảo vệ range check."
                ),
            ),
            PlayerAction::Call => (
                format!("Khuyến nghị: Call có lợi nhuận ({})", PokerCurrency::format_dual(to_call, false)),
                format!(
                    "Equity ({eq_pct:.0}%) cao hơn Pot Odds ({pot_odds_pct:.1}%), Call là quyết định dương EV."
                ),
            ),
            PlayerAction::Bet(amt) => (
                format!("Khuyến nghị: Bet {} lấy value / áp lực", PokerCurrency::format_dual(amt, false)),
                format!(
                    "Sức mạnh {hand_label} ({eq_pct:.0}% equity) nên chủ động build pot và thu phí bài chờ."
                ),
            ),
            PlayerAction::Raise(to) => (
                format!("Khuyến nghị: Raise lên {}", PokerCurrency::format_dual(to, false)),
                format!(
                    "Ưu thế range & equity ({eq_pct:.0}%) cho phép Raise để ép fold hoặc lấy value lớn."
                ),
            ),
            PlayerAction::AllIn => (
                "Khuyến nghị: All-in (Tất tay +EV)".into(),
                format!("SPR thấp / bài quá mạnh ({eq_pct:.0}% equity), đẩy hết để tối đa hóa EV."),
            ),
        }
    }

    pub fn is_same_action_bucket(a: PlayerAction, b: PlayerAction) -> bool {
        match (a, b) {
            (PlayerAction::Fold, PlayerAction::Fold)
            | (PlayerAction::Check, PlayerAction::Check)
            | (PlayerAction::Call, PlayerAction::Call)
            | (PlayerAction::AllIn, PlayerAction::AllIn) => true,
            (PlayerAction::Bet(x), PlayerAction::Bet(y)) => (x - y).abs() <= (x / 3).max(10),
            (PlayerAction::Raise(x), PlayerAction::Raise(y)) => (x - y).abs() <= (x / 3).max(15),
            (PlayerAction::AllIn, PlayerAction::Raise(_))
            | (PlayerAction::Raise(_), PlayerAction::AllIn) => true,
            _ => false,
        }
    }

    pub fn grade_decision(
        street: Street,
        chosen: PlayerAction,
        advice: &CoachAdvice,
    ) -> DecisionGrade {
        let best_ev = advice
            .ev_options
            .first()
            .map(|o| o.ev_chips)
            .unwrap_or(0.0);
        let chosen_ev = advice
            .ev_options
            .iter()
            .find(|o| Self::is_same_action_bucket(o.action, chosen))
            .map(|o| o.ev_chips)
            .unwrap_or(best_ev - 25.0);

        let same_bucket = Self::is_same_action_bucket(chosen, advice.recommended_action);
        let ev_loss_chips = if same_bucket {
            0.0
        } else {
            (best_ev - chosen_ev).max(0.0)
        };
        let ev_loss_bb = ev_loss_chips / PokerCurrency::BIG_BLIND as f64;
        let ev_loss_vnd = (ev_loss_chips * PokerCurrency::VND_PER_CHIP as f64).round() as i64;

        let rating = if same_bucket || ev_loss_bb <= 0.25 {
            GradeRating::Optimal
        } else if ev_loss_bb <= 0.90 {
            GradeRating::Good
        } else if ev_loss_bb <= 2.20 {
            GradeRating::Inaccuracy
        } else if ev_loss_bb <= 5.00 {
            GradeRating::Mistake
        } else {
            GradeRating::Blunder
        };

        let feedback = match rating {
            GradeRating::Optimal => format!(
                "Chuẩn bài! {} là lựa chọn tối ưu theo toán học EV.",
                chosen.short_label(0)
            ),
            GradeRating::Good => format!(
                "Chơi tốt ({}) — sát với phương án tối ưu {} (lệch chỉ {:.1} BB).",
                chosen.short_label(0),
                advice.recommended_action.short_label(0),
                ev_loss_bb
            ),
            GradeRating::Inaccuracy | GradeRating::Mistake | GradeRating::Blunder => format!(
                "Nên chọn {} thay vì {} — mất ước tính -{:.1} BB ({}).",
                advice.recommended_action.short_label(0),
                chosen.short_label(0),
                ev_loss_bb,
                PokerCurrency::format_vnd(ev_loss_vnd, true, false)
            ),
        };

        DecisionGrade {
            id: Uuid::new_v4(),
            street,
            chosen_action: chosen,
            recommended_action: advice.recommended_action,
            rating,
            ev_loss_chips,
            ev_loss_bb,
            ev_loss_vnd,
            feedback_vietnamese: feedback,
        }
    }

    pub fn detect_leaks(hero_hud: &PlayerHudStats, grades: &[DecisionGrade]) -> Vec<LeakReport> {
        let mut leaks = Vec::new();
        if hero_hud.hands_played < 5 {
            leaks.push(LeakReport {
                id: "warmup".into(),
                severity: LeakSeverity::Good,
                tag: "warmup".into(),
                title: "Đang thu thập dữ liệu lối chơi".into(),
                detail: format!(
                    "Bạn mới chơi {} ván. Chơi ít nhất 5 ván để Leak Finder chẩn đoán VPIP, PFR & EV chính xác.",
                    hero_hud.hands_played
                ),
                fix_tip: "Duy trì kỷ luật vị trí ở bàn 8-10 người và xem bảng Range 13×13.".into(),
            });
            return leaks;
        }

        let vpip = hero_hud.vpip_pct();
        let pfr = hero_hud.pfr_pct();
        if vpip > 32.0 {
            leaks.push(LeakReport {
                id: "high-vpip".into(),
                severity: LeakSeverity::High,
                tag: "preflop-loose".into(),
                title: format!("Vào pot quá rộng ở bàn đông (VPIP {:.0}%)", vpip),
                detail: "Ở bàn 8-10 người, VPIP chuẩn nằm quanh 16–24%. Chơi quá nhiều bài yếu khiến bạn dễ bị đè kicker và thua dài hạn.".into(),
                fix_tip: "Siết chặt bài ở UTG/UTG+1/UTG+2 (xem tab Range 13×13). Chỉ mở rộng khi ngồi CO/BTN.".into(),
            });
        } else if vpip < 12.0 && hero_hud.hands_played >= 15 {
            leaks.push(LeakReport {
                id: "low-vpip".into(),
                severity: LeakSeverity::Medium,
                tag: "preflop-nit".into(),
                title: format!("Chơi hơi quá chặt (VPIP {:.0}%)", vpip),
                detail: "Bỏ lỡ nhiều cơ hội cướp blind ở vị trí CO/BTN/SB.".into(),
                fix_tip: "Mở rộng range steal với suited connectors và Ax suited khi ngồi Late Position.".into(),
            });
        }

        if (vpip - pfr) > 10.0 && hero_hud.hands_played >= 10 {
            leaks.push(LeakReport {
                id: "vpip-pfr-gap".into(),
                severity: LeakSeverity::Medium,
                tag: "limp-passive".into(),
                title: format!("Call/Limp thụ động nhiều (VPIP {:.0}% vs PFR {:.0}%)", vpip, pfr),
                detail: "Khoảng cách VPIP - PFR lớn hơn 10% cho thấy bạn limp hoặc cold-call quá nhiều thay vì Raise giành quyền chủ động.".into(),
                fix_tip: "Áp dụng nguyên tắc Raise-or-Fold khi chưa ai mở pot (ngoại trừ vài set-mine nhỏ).".into(),
            });
        }

        if hero_hud.saw_flop >= 6 && hero_hud.aggression_factor() < 1.3 {
            leaks.push(LeakReport {
                id: "passive-postflop".into(),
                severity: LeakSeverity::Medium,
                tag: "postflop-passive".into(),
                title: format!("Thiếu chủ động sau Flop (AF {:.1})", hero_hud.aggression_factor()),
                detail: "Tần suất Bet/Raise sau Flop thấp khiến đối thủ được xem lá bài miễn phí.".into(),
                fix_tip: "Tích cực C-Bet trên mặt khô và semi-bluff khi cầm bài chờ 8+ outs.".into(),
            });
        }

        let big_mistakes: Vec<_> = grades
            .iter()
            .filter(|g| matches!(g.rating, GradeRating::Mistake | GradeRating::Blunder))
            .collect();
        if !big_mistakes.is_empty() {
            let total_vnd: i64 = big_mistakes.iter().map(|g| g.ev_loss_vnd).sum();
            leaks.push(LeakReport {
                id: "ev-blunders".into(),
                severity: LeakSeverity::High,
                tag: "ev-loss".into(),
                title: format!("Phát hiện {} quyết định mất EV nặng", big_mistakes.len()),
                detail: format!(
                    "Tổng EV bị thất thoát ước tính: {}.",
                    PokerCurrency::format_vnd(total_vnd, true, false)
                ),
                fix_tip: "Mở tab AI Hand Review để luyện lại đúng tình huống bị chấm Mistake/Blunder.".into(),
            });
        }

        if leaks.is_empty() {
            leaks.push(LeakReport {
                id: "solid".into(),
                severity: LeakSeverity::Good,
                tag: "solid".into(),
                title: "Lối chơi kỷ luật & cân bằng!".into(),
                detail: format!(
                    "VPIP {:.0}% · PFR {:.0}% · AF {:.1} nằm trong vùng chuẩn Full-Ring.",
                    vpip,
                    pfr,
                    hero_hud.aggression_factor()
                ),
                fix_tip: "Tiếp tục thử thách ở chế độ Bot Pro AI hoặc Đối Mặt 3-Bet để nâng trình.".into(),
            });
        }

        leaks
    }
}
