use crate::card::{Card, SeededRng};
use crate::evaluator::HandEvaluator;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct WeightedCombo {
    pub c1: u8,
    pub c2: u8,
    pub weight: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquityResult {
    pub win_probability: f64,
    pub tie_probability: f64,
    pub equity: f64,
    pub iterations: usize,
}

pub struct EquityEngine;

impl EquityEngine {
    pub fn estimate_equity(
        hero_cards: &[Card],
        board: &[Card],
        opponent_count: usize,
        opponent_weighted_ranges: &[Vec<WeightedCombo>],
        iterations: usize,
        seed: u64,
    ) -> EquityResult {
        if hero_cards.len() < 2 || opponent_count == 0 {
            return EquityResult {
                win_probability: 1.0,
                tie_probability: 0.0,
                equity: 1.0,
                iterations: 0,
            };
        }

        let iters = iterations.max(100);
        let mut base_used: u64 = 0;
        let h0 = hero_cards[0].id;
        let h1 = hero_cards[1].id;
        base_used |= (1u64 << h0) | (1u64 << h1);
        let mut board_ids = [0u8; 5];
        let board_len = board.len().min(5);
        for (i, c) in board.iter().take(5).enumerate() {
            board_ids[i] = c.id;
            base_used |= 1u64 << c.id;
        }

        let mut remaining_deck = [0u8; 52];
        let mut rem_count = 0usize;
        for id in 0u8..52 {
            if (base_used & (1u64 << id)) == 0 {
                remaining_deck[rem_count] = id;
                rem_count += 1;
            }
        }

        // Pre-build cumulative prefix tables for each opponent range
        let mut opp_tables: Vec<(Vec<WeightedCombo>, Vec<f64>, f64)> =
            Vec::with_capacity(opponent_count);
        for idx in 0..opponent_count {
            let mut filtered = Vec::new();
            let mut prefix = Vec::new();
            let mut total = 0.0;
            if let Some(raw) = opponent_weighted_ranges.get(idx) {
                for &wc in raw {
                    if wc.weight > 0.001
                        && (base_used & (1u64 << wc.c1)) == 0
                        && (base_used & (1u64 << wc.c2)) == 0
                    {
                        total += wc.weight;
                        filtered.push(wc);
                        prefix.push(total);
                    }
                }
            }
            opp_tables.push((filtered, prefix, total));
        }

        let mut rng = SeededRng::new(seed);
        let mut wins = 0.0f64;
        let mut ties = 0.0f64;
        let mut opp_hands = vec![(0u8, 0u8); opponent_count];

        for _ in 0..iters {
            let mut used = base_used;

            // Sample opponent hole cards
            for opp_i in 0..opponent_count {
                let (ref combos, ref prefix, total_w) = opp_tables[opp_i];
                let mut picked = None;
                if total_w > 0.0 && !combos.is_empty() {
                    for _ in 0..6 {
                        let target = rng.next_f64() * total_w;
                        let pos = prefix
                            .binary_search_by(|p| {
                                p.partial_cmp(&target).unwrap_or(std::cmp::Ordering::Less)
                            })
                            .unwrap_or_else(|e| e)
                            .min(combos.len() - 1);
                        let wc = combos[pos];
                        let mask = (1u64 << wc.c1) | (1u64 << wc.c2);
                        if (used & mask) == 0 {
                            used |= mask;
                            picked = Some((wc.c1, wc.c2));
                            break;
                        }
                    }
                }
                if let Some(pair) = picked {
                    opp_hands[opp_i] = pair;
                } else {
                    let c1 = Self::draw_unused(&remaining_deck[..rem_count], &mut used, &mut rng);
                    let c2 = Self::draw_unused(&remaining_deck[..rem_count], &mut used, &mut rng);
                    opp_hands[opp_i] = (c1, c2);
                }
            }

            // Complete 5-card board
            let mut run_board = board_ids;
            for b in board_len..5 {
                run_board[b] = Self::draw_unused(&remaining_deck[..rem_count], &mut used, &mut rng);
            }

            let hero_score = HandEvaluator::evaluate_7_ids([
                h0,
                h1,
                run_board[0],
                run_board[1],
                run_board[2],
                run_board[3],
                run_board[4],
            ]);

            let mut beaten = false;
            let mut tie_count = 0usize;
            for &(o1, o2) in &opp_hands {
                let opp_score = HandEvaluator::evaluate_7_ids([
                    o1,
                    o2,
                    run_board[0],
                    run_board[1],
                    run_board[2],
                    run_board[3],
                    run_board[4],
                ]);
                if opp_score > hero_score {
                    beaten = true;
                    break;
                } else if opp_score == hero_score {
                    tie_count += 1;
                }
            }

            if !beaten {
                if tie_count == 0 {
                    wins += 1.0;
                } else {
                    ties += 1.0 / (tie_count + 1) as f64;
                }
            }
        }

        let n = iters as f64;
        let win_probability = wins / n;
        let tie_probability = ties / n;
        EquityResult {
            win_probability,
            tie_probability,
            equity: win_probability + tie_probability,
            iterations: iters,
        }
    }

    #[inline]
    fn draw_unused(deck: &[u8], used: &mut u64, rng: &mut SeededRng) -> u8 {
        for _ in 0..16 {
            let id = deck[rng.next_usize(deck.len())];
            let bit = 1u64 << id;
            if (*used & bit) == 0 {
                *used |= bit;
                return id;
            }
        }
        for &id in deck {
            let bit = 1u64 << id;
            if (*used & bit) == 0 {
                *used |= bit;
                return id;
            }
        }
        deck[0]
    }
}
