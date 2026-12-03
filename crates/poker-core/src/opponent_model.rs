use crate::card::{Card, Rank};
use crate::equity::WeightedCombo;
use crate::models::{BotArchetype, Player, PlayerAction, Street};
use crate::position::TableSize;
use crate::ranges::{CanonicalHand, PreflopRanges};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct OpponentRangeModel {
    pub seat_weights: HashMap<usize, HashMap<String, f64>>,
}

impl OpponentRangeModel {
    pub fn reset_for_players(&mut self, players: &[Player]) {
        self.seat_weights.clear();
        let all = CanonicalHand::all_169();
        for p in players {
            if !p.is_sitting_out {
                let mut m = HashMap::with_capacity(169);
                for h in &all {
                    m.insert(h.code.clone(), 1.0);
                }
                self.seat_weights.insert(p.seat_index, m);
            }
        }
    }

    pub fn update_after_action(
        &mut self,
        player: &Player,
        action: PlayerAction,
        street: Street,
        board: &[Card],
        preflop_raise_count_before: u32,
    ) {
        if matches!(action, PlayerAction::Fold) {
            self.seat_weights.insert(player.seat_index, HashMap::new());
            return;
        }
        let Some(weights) = self.seat_weights.get_mut(&player.seat_index) else {
            return;
        };

        let profile = player
            .archetype
            .unwrap_or(BotArchetype::Tag)
            .profile();
        let all = CanonicalHand::all_169();

        let board_ranks: HashSet<u8> = board.iter().map(|c| c.rank as u8).collect();
        let top_board = board_ranks.iter().copied().max().unwrap_or(0);
        let two_suit_on_board = {
            let mut sc = [0u8; 4];
            for c in board {
                sc[c.suit as usize] += 1;
            }
            sc.iter().any(|&c| c >= 2)
        };

        for h in &all {
            let cur = *weights.get(&h.code).unwrap_or(&0.5);
            let score = h.power_score();
            let mult = match street {
                Street::Preflop => match action {
                    PlayerAction::Raise(_) | PlayerAction::AllIn | PlayerAction::Bet(_) => {
                        if preflop_raise_count_before == 0 {
                            let thresh = (PreflopRanges::rfi_score_threshold(
                                player.position,
                                TableSize::Nine,
                            ) - (profile.open_looseness - 1.0) * 14.0)
                                .max(35.0);
                            if score >= thresh + 4.0 {
                                1.0
                            } else if score >= thresh - 4.0 {
                                0.55
                            } else if profile.open_looseness > 1.25 && score >= thresh - 12.0 {
                                0.25
                            } else {
                                0.04
                            }
                        } else {
                            let min_s =
                                (82.0 - (profile.three_bet_bias - 1.0) * 12.0).max(62.0);
                            if score >= min_s {
                                1.0
                            } else if matches!(h.code.as_str(), "A2s" | "A3s" | "A4s" | "A5s")
                                && profile.three_bet_bias >= 0.9
                            {
                                0.45
                            } else {
                                0.03
                            }
                        }
                    }
                    PlayerAction::Call => {
                        if preflop_raise_count_before == 0 {
                            if score >= 88.0 {
                                profile.slowplay_prob
                            } else if (48.0..=78.0).contains(&score) {
                                0.9
                            } else if h.is_pair() || h.suited {
                                0.75
                            } else {
                                (0.15 * profile.open_looseness).min(0.6)
                            }
                        } else {
                            let call_floor =
                                (58.0 - (profile.open_looseness - 1.0) * 15.0).max(40.0);
                            if score >= 94.0 {
                                if player.archetype == Some(BotArchetype::Tricky) {
                                    0.35
                                } else {
                                    0.12
                                }
                            } else if score >= call_floor {
                                0.95
                            } else if h.is_pair() {
                                0.70
                            } else if h.suited && score >= call_floor - 8.0 {
                                0.50
                            } else {
                                0.06
                            }
                        }
                    }
                    _ => 0.95,
                },
                _ => {
                    let connects = board_ranks.contains(&(h.high as u8))
                        || board_ranks.contains(&(h.low as u8));
                    let overpair = h.is_pair() && (h.high as u8) > top_board;
                    match action {
                        PlayerAction::Bet(_) | PlayerAction::Raise(_) | PlayerAction::AllIn => {
                            if overpair || connects {
                                1.0
                            } else if h.suited
                                && (two_suit_on_board || h.high >= Rank::Ten)
                            {
                                0.45 + profile.bluff_frequency * 0.5
                            } else {
                                0.12 + profile.bluff_frequency * 0.35
                            }
                        }
                        PlayerAction::Call => {
                            if connects || h.is_pair() {
                                1.0
                            } else if h.suited {
                                0.45 * profile.call_down_looseness.min(1.4)
                            } else {
                                0.12 * profile.call_down_looseness.min(1.5)
                            }
                        }
                        PlayerAction::Check => {
                            if overpair
                                || (board_ranks.contains(&(h.high as u8))
                                    && h.low >= Rank::Queen)
                            {
                                if player.archetype == Some(BotArchetype::Tricky) {
                                    0.85
                                } else {
                                    0.45
                                }
                            } else {
                                0.95
                            }
                        }
                        PlayerAction::Fold => 0.0,
                    }
                }
            };
            weights.insert(h.code.clone(), (cur * mult).max(0.01));
        }
    }

    pub fn weighted_combos(&self, seat_index: usize, dead_cards: &[Card]) -> Vec<WeightedCombo> {
        let Some(weights) = self.seat_weights.get(&seat_index) else {
            return vec![];
        };
        if weights.is_empty() {
            return vec![];
        }
        let mut dead_mask: u64 = 0;
        for c in dead_cards {
            dead_mask |= 1u64 << c.id;
        }
        let mut out = Vec::with_capacity(512);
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
                let canon = CanonicalHand::from_ranks(r1, r2, s1 == s2);
                let w = *weights.get(&canon.code).unwrap_or(&0.05);
                if w > 0.04 {
                    out.push(WeightedCombo { c1: i, c2: j, weight: w });
                }
            }
        }
        out
    }

    pub fn describe_range_vietnamese(&self, player: &Player) -> String {
        let arch_tag = if player.is_human {
            "HUMAN".to_string()
        } else {
            player
                .archetype
                .map(|a| a.short_tag().to_string())
                .unwrap_or_else(|| "BOT".into())
        };
        let style_hint = match player.archetype {
            Some(BotArchetype::GtoShark) => "Đánh theo vị trí, sizing chuẩn, biết 3-bet light & barrel.",
            Some(BotArchetype::Tag) => "Range chặt gọn, tôn trọng raise lớn, ít bluff vô lý.",
            Some(BotArchetype::Lag) => "Range mở rất rộng, hay squeeze & bluff mạnh trên mặt ướt.",
            Some(BotArchetype::CallingStation) => "Call rất thoáng với bài trung bình — ưu tiên value bet lớn, hạn chế bluff.",
            Some(BotArchetype::Nit) => "Siêu chặt, chỉ đẩy mạnh khi có bài cực to — dễ khai thác bằng cướp blind.",
            Some(BotArchetype::Tricky) => "Hay check-raise, slowplay set/hai đôi và thỉnh thoảng limp-reraise preflop.",
            None => "Người chơi thật — quan sát lịch sử VPIP/PFR & nhịp độ bet để đọc range.",
        };
        format!(
            "{} ({}, VPIP {:.0}%, AF {:.1}): {}",
            player.name,
            arch_tag,
            player.hud.vpip_pct(),
            player.hud.aggression_factor(),
            style_hint
        )
    }
}
