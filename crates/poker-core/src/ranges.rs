use crate::card::{Card, Rank};
use crate::position::{Position, PositionGroup, TableSize};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalHand {
    pub high: Rank,
    pub low: Rank,
    pub suited: bool,
    pub code: String,
}

impl CanonicalHand {
    pub fn from_ranks(r1: Rank, r2: Rank, suited: bool) -> Self {
        let (high, low) = if r1 >= r2 { (r1, r2) } else { (r2, r1) };
        let is_pair = high == low;
        let suited = !is_pair && suited;
        let code = if is_pair {
            format!("{}{}", high.symbol(), low.symbol())
        } else {
            format!("{}{}{}", high.symbol(), low.symbol(), if suited { 's' } else { 'o' })
        };
        Self {
            high,
            low,
            suited,
            code,
        }
    }

    pub fn from_cards(cards: &[Card]) -> Option<Self> {
        if cards.len() < 2 {
            return None;
        }
        Some(Self::from_ranks(
            cards[0].rank,
            cards[1].rank,
            cards[0].suit == cards[1].suit,
        ))
    }

    pub fn is_pair(&self) -> bool {
        self.high == self.low
    }

    pub fn gap(&self) -> u8 {
        (self.high as u8).saturating_sub(self.low as u8)
    }

    /// Exact 169-hand preflop power score (0..=100) matching `PreflopRanges.swift`.
    pub fn power_score(&self) -> f64 {
        if self.is_pair() {
            return match self.high {
                Rank::Ace => 100.0,
                Rank::King => 96.0,
                Rank::Queen => 92.0,
                Rank::Jack => 88.0,
                Rank::Ten => 84.0,
                Rank::Nine => 79.0,
                Rank::Eight => 74.0,
                Rank::Seven => 69.0,
                Rank::Six => 64.0,
                Rank::Five => 60.0,
                Rank::Four => 56.0,
                Rank::Three => 53.0,
                Rank::Two => 50.0,
            };
        }

        match self.code.as_str() {
            "AKs" => return 94.0,
            "AKo" => return 90.0,
            "AQs" => return 87.0,
            "AJs" => return 82.0,
            "KQs" => return 82.0,
            "AQo" => return 80.0,
            "ATs" => return 77.0,
            "KJs" => return 77.0,
            "QJs" => return 75.0,
            "JTs" => return 74.0,
            "KQo" => return 74.0,
            "AJo" => return 73.0,
            "KTs" => return 72.0,
            "QTs" => return 71.0,
            "A5s" => return 70.0,
            "T9s" => return 69.0,
            "A4s" => return 68.0,
            "KJo" => return 67.0,
            "98s" => return 66.0,
            "ATo" => return 66.0,
            "87s" => return 64.0,
            "QJo" => return 64.0,
            "76s" => return 61.0,
            _ => {}
        }

        let hi = self.high as u8 as f64;
        let lo = self.low as u8 as f64;
        let mut score = hi * 3.1 + lo * 1.45 + if self.suited { 9.5 } else { 0.0 };
        let gap = self.gap();
        match gap {
            1 => score += if self.suited { 7.0 } else { 3.5 },
            2 => score += if self.suited { 4.5 } else { 1.5 },
            3 => score += if self.suited { 2.0 } else { 0.0 },
            g if g >= 5 => score -= (g - 4) as f64 * 1.6,
            _ => {}
        }
        if hi >= 12.0 && lo >= 10.0 {
            score += 6.5;
        }
        if self.high == Rank::Ace && self.suited {
            score += 5.5;
        }
        if self.high == Rank::King && self.suited {
            score += 2.5;
        }
        score.clamp(5.0, 95.0)
    }

    pub fn all_169() -> Vec<CanonicalHand> {
        let mut out = Vec::with_capacity(169);
        for (r_idx, &r1) in Rank::ALL_DESC.iter().enumerate() {
            for (c_idx, &r2) in Rank::ALL_DESC.iter().enumerate() {
                if r_idx == c_idx {
                    out.push(CanonicalHand::from_ranks(r1, r2, false));
                } else if c_idx > r_idx {
                    out.push(CanonicalHand::from_ranks(r1, r2, true));
                } else {
                    out.push(CanonicalHand::from_ranks(r2, r1, false));
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RangeActionKind {
    Raise,
    Mixed,
    Call,
    Fold,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeCell {
    pub code: String,
    pub row: usize,
    pub col: usize,
    pub action: RangeActionKind,
    pub frequency: f64,
    pub power_score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PreflopGtoRec {
    Fold,
    Limp,
    Call,
    OpenRaise(f64),
    IsoRaise(f64),
    ThreeBet(f64),
    FourBet(f64),
    AllInJam,
}

pub struct PreflopRanges;

impl PreflopRanges {
    pub fn rfi_score_threshold(pos: Position, table_size: TableSize) -> f64 {
        let base = match pos {
            Position::Utg => 71.0,
            Position::Utg1 => 68.5,
            Position::Utg2 => 66.0,
            Position::Mp => 63.5,
            Position::Lj => 61.5,
            Position::Hj => 58.0,
            Position::Co => 53.0,
            Position::Btn => 44.0,
            Position::Sb => 48.0,
            Position::Bb => 40.0,
        };
        let ring_adj = match table_size {
            TableSize::Ten => 1.5,
            TableSize::Nine => 0.0,
            TableSize::Eight => -1.5,
        };
        base + ring_adj
    }

    pub fn evaluate_unopened_or_limped(
        hand: &CanonicalHand,
        pos: Position,
        table_size: TableSize,
        limper_count: usize,
        eff_stack_bb: f64,
    ) -> (PreflopGtoRec, &'static str) {
        let score = hand.power_score();
        let threshold = Self::rfi_score_threshold(pos, table_size);

        if eff_stack_bb <= 14.0 {
            if score >= threshold - 4.0 {
                return (PreflopGtoRec::AllInJam, "All-in 100%");
            }
            return (PreflopGtoRec::Fold, "Fold 100%");
        }

        if limper_count == 0 {
            let open_bb = if pos == Position::Btn { 2.5 } else { 3.0 };
            if score >= threshold + 3.0 {
                (PreflopGtoRec::OpenRaise(open_bb), "Raise 100%")
            } else if score >= threshold - 1.5 {
                (PreflopGtoRec::OpenRaise(open_bb), "Raise 70% · Fold 30%")
            } else {
                (PreflopGtoRec::Fold, "Fold 100%")
            }
        } else {
            let iso_threshold = threshold + (limper_count.min(3) as f64) * 2.2;
            let iso_size = 3.0 + limper_count as f64;
            if score >= iso_threshold {
                (PreflopGtoRec::IsoRaise(iso_size), "Iso-Raise 100%")
            } else {
                let speculative = hand.is_pair()
                    || (hand.suited
                        && (hand.high == Rank::Ace
                            || (hand.gap() <= 2 && hand.low as u8 >= 5)));
                if speculative
                    && matches!(
                        pos,
                        Position::Mp
                            | Position::Lj
                            | Position::Hj
                            | Position::Co
                            | Position::Btn
                            | Position::Sb
                    )
                {
                    (PreflopGtoRec::Limp, "Over-limp 75% · Fold 25%")
                } else if pos == Position::Sb && score >= 46.0 {
                    (PreflopGtoRec::Limp, "Complete SB 80%")
                } else {
                    (PreflopGtoRec::Fold, "Fold 100%")
                }
            }
        }
    }

    pub fn evaluate_vs_open(
        hand: &CanonicalHand,
        hero_pos: Position,
        opener_pos: Position,
        open_size_bb: f64,
        num_callers: usize,
        eff_stack_bb: f64,
    ) -> (PreflopGtoRec, &'static str) {
        let score = hand.power_score();
        let opener_tightness: f64 = match opener_pos {
            Position::Utg | Position::Utg1 => 6.5,
            Position::Utg2 | Position::Mp | Position::Lj => 3.5,
            Position::Hj => 1.5,
            Position::Co => -1.5,
            Position::Btn | Position::Sb => -4.0,
            Position::Bb => 0.0,
        };
        let ip = hero_pos.is_in_position(opener_pos);
        let value_3bet_threshold = 82.0 + (opener_tightness * 0.7).max(0.0);
        let is_bluff_3bet = matches!(
            hand.code.as_str(),
            "A2s" | "A3s" | "A4s" | "A5s" | "KJs" | "KTs" | "QJs"
        );

        let call_base = if hero_pos == Position::Bb {
            52.0 + opener_tightness * 0.5 - (num_callers.min(3) as f64) * 2.5
                + ((open_size_bb - 3.0) * 3.0).max(0.0)
        } else {
            let conn_bonus =
                if (hand.is_pair() || (hand.suited && hand.gap() <= 2)) && num_callers >= 1 {
                    -5.0
                } else {
                    0.0
                };
            64.0 + opener_tightness * 0.7
                + if ip { -3.0 } else { 3.5 }
                + conn_bonus
                + ((open_size_bb - 3.0) * 3.5).max(0.0)
        };

        if eff_stack_bb <= 20.0 && score >= value_3bet_threshold - 3.0 {
            (PreflopGtoRec::AllInJam, "3-Bet Jam 100%")
        } else if score >= value_3bet_threshold {
            (PreflopGtoRec::ThreeBet(if ip { 3.0 } else { 3.8 }), "3-Bet 100%")
        } else if is_bluff_3bet
            && num_callers == 0
            && matches!(hero_pos, Position::Btn | Position::Co | Position::Sb | Position::Bb)
            && opener_pos.group() != PositionGroup::Early
        {
            (
                PreflopGtoRec::ThreeBet(if ip { 3.0 } else { 3.8 }),
                "3-Bet Bluff 65% · Call 35%",
            )
        } else if score >= call_base {
            (PreflopGtoRec::Call, "Call 85% · 3-Bet 15%")
        } else if hand.is_pair() && eff_stack_bb >= open_size_bb * 12.0 && open_size_bb <= 4.0 {
            (PreflopGtoRec::Call, "Set-Mine Call 80%")
        } else {
            (PreflopGtoRec::Fold, "Fold 100%")
        }
    }

    pub fn evaluate_vs_three_bet(
        hand: &CanonicalHand,
        raise_count: u32,
        ip: bool,
        call_bb: f64,
        eff_stack_bb: f64,
    ) -> (PreflopGtoRec, &'static str) {
        let score = hand.power_score();
        if raise_count >= 3 {
            if score >= 94.0 {
                return (PreflopGtoRec::AllInJam, "All-in 100%");
            }
            if score >= 88.0 && eff_stack_bb >= 45.0 {
                return (PreflopGtoRec::Call, "Call 75% · Fold 25%");
            }
            return (PreflopGtoRec::Fold, "Fold 100%");
        }

        if score >= 92.0 {
            if eff_stack_bb <= 45.0 {
                (PreflopGtoRec::AllInJam, "4-Bet Jam 100%")
            } else {
                (PreflopGtoRec::FourBet(if ip { 2.3 } else { 2.6 }), "4-Bet 100%")
            }
        } else if (score >= 76.0 || (ip && score >= 71.0)) && call_bb <= eff_stack_bb * 0.22 {
            (PreflopGtoRec::Call, "Call 80% · Fold 20%")
        } else if hand.code == "A5s" && ip {
            (PreflopGtoRec::FourBet(2.3), "4-Bet Bluff 55% · Fold 45%")
        } else {
            (PreflopGtoRec::Fold, "Fold 100%")
        }
    }

    pub fn build_chart_matrix(pos: Position, table_size: TableSize) -> Vec<RangeCell> {
        let threshold = Self::rfi_score_threshold(pos, table_size);
        let mut cells = Vec::with_capacity(169);
        for (row, &r1) in Rank::ALL_DESC.iter().enumerate() {
            for (col, &r2) in Rank::ALL_DESC.iter().enumerate() {
                let hand = if row == col {
                    CanonicalHand::from_ranks(r1, r2, false)
                } else if col > row {
                    CanonicalHand::from_ranks(r1, r2, true)
                } else {
                    CanonicalHand::from_ranks(r2, r1, false)
                };
                let score = hand.power_score();
                let (action, frequency) = if score >= threshold + 3.0 {
                    (RangeActionKind::Raise, 1.0)
                } else if score >= threshold - 2.0 {
                    (RangeActionKind::Mixed, 0.65)
                } else if matches!(pos, Position::Sb | Position::Bb) && score >= threshold - 7.0 {
                    (RangeActionKind::Call, 0.50)
                } else {
                    (RangeActionKind::Fold, 0.0)
                };
                cells.push(RangeCell {
                    code: hand.code,
                    row,
                    col,
                    action,
                    frequency,
                    power_score: score,
                });
            }
        }
        cells
    }
}
