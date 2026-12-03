use crate::board::BoardAnalyzer;
use crate::card::{Card, PokerCurrency, Rank};
use crate::equity::{EquityEngine, WeightedCombo};
use crate::evaluator::HandEvaluator;
use crate::ranges::CanonicalHand;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VillainRangePreset {
    Random100,
    Tight12,
    Tag18,
    Loose32,
    SpecificHand,
}

impl VillainRangePreset {
    pub fn min_score(self) -> f64 {
        match self {
            VillainRangePreset::Random100 => 0.0,
            VillainRangePreset::Tight12 => 74.0,
            VillainRangePreset::Tag18 => 66.0,
            VillainRangePreset::Loose32 => 54.0,
            VillainRangePreset::SpecificHand => 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquityCalculationReport {
    pub equity_pct: f64,
    pub win_pct: f64,
    pub tie_pct: f64,
    pub lose_pct: f64,
    pub current_hand_description: String,
    pub outs_count: u8,
    pub rule_of_2_and_4_pct: f64,
    pub draw_description: String,
    pub required_pot_odds_pct: f64,
    pub ev_of_call_chips: f64,
    pub call_verdict: String,
    pub iterations: usize,
}

pub struct EquityCalculatorService;

impl EquityCalculatorService {
    #[allow(clippy::too_many_arguments)]
    pub fn calculate(
        hero_cards: &[Card],
        board: &[Card],
        villain_preset: VillainRangePreset,
        villain_specific_cards: &[Card],
        opponent_count: usize,
        pot_chips: i64,
        to_call_chips: i64,
        iterations: usize,
    ) -> EquityCalculationReport {
        let opp_n = opponent_count.clamp(1, 8);
        let iters = iterations.clamp(500, 10_000);

        let mut dead_mask: u64 = 0;
        for c in hero_cards.iter().chain(board.iter()) {
            dead_mask |= 1u64 << c.id;
        }

        let mut opp_ranges: Vec<Vec<WeightedCombo>> = Vec::with_capacity(opp_n);
        if villain_preset == VillainRangePreset::SpecificHand && villain_specific_cards.len() == 2 {
            let v0 = villain_specific_cards[0].id;
            let v1 = villain_specific_cards[1].id;
            if (dead_mask & ((1u64 << v0) | (1u64 << v1))) == 0 {
                opp_ranges.push(vec![WeightedCombo {
                    c1: v0,
                    c2: v1,
                    weight: 1.0,
                }]);
            }
        }
        let min_score = villain_preset.min_score();
        let range_combos = if min_score > 0.0 {
            let mut v = Vec::new();
            for i in 0u8..52 {
                if (dead_mask & (1u64 << i)) != 0 {
                    continue;
                }
                let r1 = Rank::from_u8((i / 4) + 2).unwrap();
                let s1 = i % 4;
                for j in (i + 1)..52 {
                    if (dead_mask & (1u64 << j)) != 0 {
                        continue;
                    }
                    let r2 = Rank::from_u8((j / 4) + 2).unwrap();
                    let s2 = j % 4;
                    let c = CanonicalHand::from_ranks(r1, r2, s1 == s2);
                    if c.power_score() >= min_score {
                        v.push(WeightedCombo {
                            c1: i,
                            c2: j,
                            weight: 1.0,
                        });
                    }
                }
            }
            v
        } else {
            vec![]
        };

        while opp_ranges.len() < opp_n {
            opp_ranges.push(range_combos.clone());
        }

        let res = EquityEngine::estimate_equity(
            hero_cards,
            board,
            opp_n,
            &opp_ranges,
            iters,
            0x5EED_CAFE_1234_5678 ^ ((hero_cards.first().map(|c| c.id).unwrap_or(0) as u64) << 16),
        );

        let mut all = hero_cards.to_vec();
        all.extend_from_slice(board);
        let eval = HandEvaluator::evaluate(&all);
        let made = BoardAnalyzer::classify_made_hand(hero_cards, board);
        let draws = BoardAnalyzer::analyze_draws(hero_cards, board, made);
        let rule_pct = match board.len() {
            3 => (draws.estimated_outs as f64) * 4.0,
            4 => (draws.estimated_outs as f64) * 2.0,
            _ => 0.0,
        };

        let pot = pot_chips.max(0);
        let call = to_call_chips.max(0);
        let req_odds = if call > 0 && pot + call > 0 {
            (call as f64 / (pot + call) as f64) * 100.0
        } else {
            0.0
        };
        let ev_call = if call > 0 {
            res.equity * (pot + call) as f64 - call as f64
        } else {
            res.equity * pot as f64
        };

        let call_verdict = if call == 0 {
            format!(
                "Chưa cần Call — Equity {:.1}% trong pot {}.",
                res.equity * 100.0,
                PokerCurrency::format_chips(pot, false)
            )
        } else if ev_call >= 0.0 {
            format!(
                "CALL +EV ({}) — Equity {:.1}% vượt ngưỡng Pot Odds {:.1}%.",
                PokerCurrency::format_chips(ev_call.round() as i64, true),
                res.equity * 100.0,
                req_odds
            )
        } else {
            format!(
                "FOLD ({}) — Equity {:.1}% chưa đủ so với Pot Odds {:.1}% (trừ khi Implied Odds rất lớn).",
                PokerCurrency::format_chips(ev_call.round() as i64, true),
                res.equity * 100.0,
                req_odds
            )
        };

        let win_pct = res.win_probability * 100.0;
        let tie_pct = res.tie_probability * 100.0;
        let equity_pct = res.equity * 100.0;
        let lose_pct = (100.0 - win_pct - tie_pct).max(0.0);

        EquityCalculationReport {
            equity_pct,
            win_pct,
            tie_pct,
            lose_pct,
            current_hand_description: if board.len() >= 3 {
                eval.description
            } else {
                CanonicalHand::from_cards(hero_cards)
                    .map(|c| format!("{} ({:.0}/100)", c.code, c.power_score()))
                    .unwrap_or_else(|| "Preflop".into())
            },
            outs_count: draws.estimated_outs,
            rule_of_2_and_4_pct: rule_pct,
            draw_description: draws.summary_vietnamese,
            required_pot_odds_pct: req_odds,
            ev_of_call_chips: ev_call,
            call_verdict,
            iterations: res.iterations,
        }
    }
}
