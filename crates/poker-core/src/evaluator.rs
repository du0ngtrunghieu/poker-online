use crate::card::{Card, Rank};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HandCategory {
    HighCard = 0,
    OnePair = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
    RoyalFlush = 9,
}

impl HandCategory {
    pub fn vietnamese_name(self) -> &'static str {
        match self {
            HandCategory::HighCard => "Mậu thầu (High Card)",
            HandCategory::OnePair => "Một đôi (One Pair)",
            HandCategory::TwoPair => "Hai đôi (Two Pair)",
            HandCategory::ThreeOfAKind => "Sám cô (Three of a Kind)",
            HandCategory::Straight => "Sảnh (Straight)",
            HandCategory::Flush => "Thùng (Flush)",
            HandCategory::FullHouse => "Cù lũ (Full House)",
            HandCategory::FourOfAKind => "Tứ quý (Four of a Kind)",
            HandCategory::StraightFlush => "Thùng phá sảnh (Straight Flush)",
            HandCategory::RoyalFlush => "Sảnh chúa (Royal Flush)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatedHand {
    pub category: HandCategory,
    pub score: u32,
    pub primary_ranks: Vec<u8>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WinningCardsEvaluation {
    pub hand: EvaluatedHand,
    pub best_five_card_ids: Vec<u8>,
    pub core_hit_card_ids: Vec<u8>,
}

pub struct HandEvaluator;

impl HandEvaluator {
    #[inline]
    fn encode(cat: u32, k1: u32, k2: u32, k3: u32, k4: u32, k5: u32) -> u32 {
        (cat << 20) | (k1 << 16) | (k2 << 12) | (k3 << 8) | (k4 << 4) | k5
    }

    #[inline]
    fn straight_high(mask: u16) -> u8 {
        for high in (6u8..=14).rev() {
            let low_bit = high - 6; // high=14 -> bit 8 (Ten) .. bit 12 (Ace)
            let window = 0x1Fu16 << low_bit;
            if (mask & window) == window {
                return high;
            }
        }
        // Wheel A-2-3-4-5: bits 12, 0, 1, 2, 3 = 0x100F
        if (mask & 0x100F) == 0x100F {
            return 5;
        }
        0
    }

    #[inline]
    fn top_ranks_from_mask(mask: u16, count: usize) -> [u8; 5] {
        let mut out = [0u8; 5];
        let mut found = 0usize;
        for bit in (0u8..13).rev() {
            if (mask & (1u16 << bit)) != 0 {
                out[found] = bit + 2;
                found += 1;
                if found == count {
                    break;
                }
            }
        }
        out
    }

    /// Zero-allocation fast evaluator for 5..=7 card IDs (`0..52`).
    #[inline]
    pub fn evaluate_card_ids(ids: &[u8]) -> u32 {
        let mut suit_masks = [0u16; 4];
        let mut suit_counts = [0u8; 4];
        let mut all_mask: u16 = 0;
        let mut rank_counts_packed: u64 = 0;

        for &id in ids {
            let rank_idx = (id / 4) as usize;
            let suit_idx = (id % 4) as usize;
            let bit = 1u16 << rank_idx;
            suit_masks[suit_idx] |= bit;
            suit_counts[suit_idx] += 1;
            all_mask |= bit;
            rank_counts_packed += 1u64 << (rank_idx * 3);
        }

        let mut flush_mask: u16 = 0;
        for s in 0..4 {
            if suit_counts[s] >= 5 {
                flush_mask = suit_masks[s];
                break;
            }
        }

        if flush_mask != 0 {
            let sf = Self::straight_high(flush_mask);
            if sf == 14 {
                return Self::encode(9, 14, 0, 0, 0, 0);
            }
            if sf > 0 {
                return Self::encode(8, sf as u32, 0, 0, 0, 0);
            }
        }

        let mut quad: u8 = 0;
        let mut trips1: u8 = 0;
        let mut trips2: u8 = 0;
        let mut pair1: u8 = 0;
        let mut pair2: u8 = 0;

        for bit in (0u8..13).rev() {
            let cnt = ((rank_counts_packed >> (bit * 3)) & 0x7) as u8;
            let rank = bit + 2;
            match cnt {
                4 => quad = rank,
                3 => {
                    if trips1 == 0 {
                        trips1 = rank;
                    } else if trips2 == 0 {
                        trips2 = rank;
                    }
                }
                2 => {
                    if pair1 == 0 {
                        pair1 = rank;
                    } else if pair2 == 0 {
                        pair2 = rank;
                    }
                }
                _ => {}
            }
        }

        if quad > 0 {
            let rem = all_mask & !(1u16 << (quad - 2));
            let k = Self::top_ranks_from_mask(rem, 1);
            return Self::encode(7, quad as u32, k[0] as u32, 0, 0, 0);
        }

        if trips1 > 0 && (pair1 > 0 || trips2 > 0) {
            let pair_part = pair1.max(trips2);
            return Self::encode(6, trips1 as u32, pair_part as u32, 0, 0, 0);
        }

        if flush_mask != 0 {
            let k = Self::top_ranks_from_mask(flush_mask, 5);
            return Self::encode(
                5,
                k[0] as u32,
                k[1] as u32,
                k[2] as u32,
                k[3] as u32,
                k[4] as u32,
            );
        }

        let st = Self::straight_high(all_mask);
        if st > 0 {
            return Self::encode(4, st as u32, 0, 0, 0, 0);
        }

        if trips1 > 0 {
            let rem = all_mask & !(1u16 << (trips1 - 2));
            let k = Self::top_ranks_from_mask(rem, 2);
            return Self::encode(3, trips1 as u32, k[0] as u32, k[1] as u32, 0, 0);
        }

        if pair1 > 0 && pair2 > 0 {
            let rem = all_mask & !((1u16 << (pair1 - 2)) | (1u16 << (pair2 - 2)));
            let k = Self::top_ranks_from_mask(rem, 1);
            return Self::encode(2, pair1 as u32, pair2 as u32, k[0] as u32, 0, 0);
        }

        if pair1 > 0 {
            let rem = all_mask & !(1u16 << (pair1 - 2));
            let k = Self::top_ranks_from_mask(rem, 3);
            return Self::encode(
                1,
                pair1 as u32,
                k[0] as u32,
                k[1] as u32,
                k[2] as u32,
                0,
            );
        }

        let k = Self::top_ranks_from_mask(all_mask, 5);
        Self::encode(
            0,
            k[0] as u32,
            k[1] as u32,
            k[2] as u32,
            k[3] as u32,
            k[4] as u32,
        )
    }

    pub fn evaluate_7_ids(cards: [u8; 7]) -> u32 {
        Self::evaluate_card_ids(&cards)
    }

    pub fn evaluate(cards: &[Card]) -> EvaluatedHand {
        if cards.is_empty() {
            return EvaluatedHand {
                category: HandCategory::HighCard,
                score: 0,
                primary_ranks: vec![],
                description: HandCategory::HighCard.vietnamese_name().into(),
            };
        }
        let ids: Vec<u8> = cards.iter().map(|c| c.id).collect();
        let score = Self::evaluate_card_ids(&ids);
        let cat_val = score >> 20;
        let category = match cat_val {
            9 => HandCategory::RoyalFlush,
            8 => HandCategory::StraightFlush,
            7 => HandCategory::FourOfAKind,
            6 => HandCategory::FullHouse,
            5 => HandCategory::Flush,
            4 => HandCategory::Straight,
            3 => HandCategory::ThreeOfAKind,
            2 => HandCategory::TwoPair,
            1 => HandCategory::OnePair,
            _ => HandCategory::HighCard,
        };
        let k1 = ((score >> 16) & 0xF) as u8;
        let k2 = ((score >> 12) & 0xF) as u8;
        let k3 = ((score >> 8) & 0xF) as u8;
        let k4 = ((score >> 4) & 0xF) as u8;
        let k5 = (score & 0xF) as u8;
        let primary_ranks: Vec<u8> = [k1, k2, k3, k4, k5]
            .into_iter()
            .filter(|&r| r >= 2)
            .collect();

        let rname = |r: u8| -> &'static str {
            Rank::from_u8(r).map(|rk| rk.display_face()).unwrap_or("?")
        };
        let description = match category {
            HandCategory::RoyalFlush => "Sảnh chúa (Royal Flush)".into(),
            HandCategory::StraightFlush => format!("Thùng phá sảnh cao {}", rname(k1)),
            HandCategory::FourOfAKind => format!("Tứ quý {}", rname(k1)),
            HandCategory::FullHouse => format!("Cù lũ {} đầy {}", rname(k1), rname(k2)),
            HandCategory::Flush => format!("Thùng cao {}", rname(k1)),
            HandCategory::Straight => format!("Sảnh cao {}", rname(k1)),
            HandCategory::ThreeOfAKind => format!("Sám cô {}", rname(k1)),
            HandCategory::TwoPair => format!("Hai đôi {} & {}", rname(k1), rname(k2)),
            HandCategory::OnePair => format!("Đôi {}", rname(k1)),
            HandCategory::HighCard => format!("Mậu thầu {}", rname(k1)),
        };

        EvaluatedHand {
            category,
            score,
            primary_ranks,
            description,
        }
    }

    pub fn evaluate_with_winning_cards(cards: &[Card]) -> WinningCardsEvaluation {
        let n = cards.len().min(7);
        if n < 5 {
            let hand = Self::evaluate(&cards[..n]);
            let best_ids: Vec<u8> = cards[..n].iter().map(|c| c.id).collect();
            let core_ids = Self::extract_core_hit_ids(&cards[..n], &hand);
            return WinningCardsEvaluation {
                hand,
                best_five_card_ids: best_ids,
                core_hit_card_ids: core_ids,
            };
        }

        let slice = &cards[..n];
        let mut best_score = 0u32;
        let mut best_five = [slice[0], slice[1], slice[2], slice[3], slice[4]];
        for a in 0..n {
            for b in (a + 1)..n {
                for c in (b + 1)..n {
                    for d in (c + 1)..n {
                        for e in (d + 1)..n {
                            let ids = [slice[a].id, slice[b].id, slice[c].id, slice[d].id, slice[e].id];
                            let sc = Self::evaluate_card_ids(&ids);
                            if sc > best_score {
                                best_score = sc;
                                best_five = [slice[a], slice[b], slice[c], slice[d], slice[e]];
                            }
                        }
                    }
                }
            }
        }

        let hand = Self::evaluate(&best_five);
        let best_five_card_ids: Vec<u8> = best_five.iter().map(|c| c.id).collect();
        let core_hit_card_ids = Self::extract_core_hit_ids(&best_five, &hand);

        WinningCardsEvaluation {
            hand,
            best_five_card_ids,
            core_hit_card_ids,
        }
    }

    fn extract_core_hit_ids(best_five: &[Card], hand: &EvaluatedHand) -> Vec<u8> {
        let mut out = HashSet::new();
        match hand.category {
            HandCategory::HighCard => {}
            HandCategory::OnePair | HandCategory::ThreeOfAKind | HandCategory::FourOfAKind => {
                if let Some(&r0) = hand.primary_ranks.first() {
                    for c in best_five {
                        if c.rank as u8 == r0 {
                            out.insert(c.id);
                        }
                    }
                }
            }
            HandCategory::TwoPair => {
                if hand.primary_ranks.len() >= 2 {
                    let r0 = hand.primary_ranks[0];
                    let r1 = hand.primary_ranks[1];
                    for c in best_five {
                        if c.rank as u8 == r0 || c.rank as u8 == r1 {
                            out.insert(c.id);
                        }
                    }
                }
            }
            HandCategory::Straight
            | HandCategory::Flush
            | HandCategory::FullHouse
            | HandCategory::StraightFlush
            | HandCategory::RoyalFlush => {
                for c in best_five {
                    out.insert(c.id);
                }
            }
        }
        let mut v: Vec<u8> = out.into_iter().collect();
        v.sort_unstable();
        v
    }
}
