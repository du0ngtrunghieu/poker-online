use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PotSlice {
    pub amount: i64,
    pub eligible_seat_ids: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PotAward {
    pub pot_index: usize,
    pub seat_index: usize,
    pub amount: i64,
}

pub struct PotManager;

impl PotManager {
    pub fn build_pots(
        contributions: &HashMap<usize, i64>,
        folded_seats: &HashSet<usize>,
    ) -> Vec<PotSlice> {
        let positive: Vec<(usize, i64)> = contributions
            .iter()
            .filter_map(|(&s, &v)| if v > 0 { Some((s, v)) } else { None })
            .collect();
        if positive.is_empty() {
            return vec![];
        }

        let levels: BTreeSet<i64> = positive.iter().map(|&(_, v)| v).collect();
        let mut slices: Vec<PotSlice> = Vec::new();
        let mut prev_level = 0i64;

        for level in levels {
            let delta = level - prev_level;
            if delta <= 0 {
                continue;
            }
            let contributors: Vec<usize> = positive
                .iter()
                .filter_map(|&(s, v)| if v >= level { Some(s) } else { None })
                .collect();
            let slice_amount = delta * (contributors.len() as i64);
            let mut eligible: Vec<usize> = contributors
                .into_iter()
                .filter(|s| !folded_seats.contains(s))
                .collect();
            eligible.sort_unstable();

            if let Some(last) = slices.last_mut() {
                if last.eligible_seat_ids == eligible {
                    last.amount += slice_amount;
                    prev_level = level;
                    continue;
                }
            }
            slices.push(PotSlice {
                amount: slice_amount,
                eligible_seat_ids: eligible,
            });
            prev_level = level;
        }

        // Merge dead/empty-eligible slices into the preceding pot slice (if any).
        if slices.len() > 1 {
            let mut cleaned: Vec<PotSlice> = Vec::with_capacity(slices.len());
            for slice in slices {
                if slice.eligible_seat_ids.is_empty() {
                    if let Some(prev) = cleaned.last_mut() {
                        prev.amount += slice.amount;
                    } else {
                        cleaned.push(slice);
                    }
                } else {
                    cleaned.push(slice);
                }
            }
            slices = cleaned;
        }

        slices
    }

    pub fn resolve_showdown(
        pots: &[PotSlice],
        hand_scores: &HashMap<usize, u32>,
        seat_order_from_left_of_button: &[usize],
    ) -> Vec<PotAward> {
        let mut awards = Vec::new();
        for (pot_idx, pot) in pots.iter().enumerate() {
            let contenders: Vec<usize> = pot
                .eligible_seat_ids
                .iter()
                .copied()
                .filter(|s| hand_scores.contains_key(s))
                .collect();
            if contenders.is_empty() {
                continue;
            }
            let best_score = contenders
                .iter()
                .filter_map(|s| hand_scores.get(s))
                .copied()
                .max()
                .unwrap_or(0);
            let winners: Vec<usize> = contenders
                .into_iter()
                .filter(|s| hand_scores.get(s).copied() == Some(best_score))
                .collect();
            if winners.is_empty() {
                continue;
            }

            let base_share = pot.amount / (winners.len() as i64);
            let remainder = (pot.amount % (winners.len() as i64)) as usize;

            let mut ordered_winners: Vec<usize> = seat_order_from_left_of_button
                .iter()
                .copied()
                .filter(|s| winners.contains(s))
                .collect();
            for &w in &winners {
                if !ordered_winners.contains(&w) {
                    ordered_winners.push(w);
                }
            }

            for (i, seat) in ordered_winners.iter().copied().enumerate() {
                let extra = if i < remainder { 1 } else { 0 };
                let amount = base_share + extra;
                if amount > 0 {
                    awards.push(PotAward {
                        pot_index: pot_idx,
                        seat_index: seat,
                        amount,
                    });
                }
            }
        }
        awards
    }
}
