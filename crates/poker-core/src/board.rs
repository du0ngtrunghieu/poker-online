use crate::card::{Card, Rank, Suit};
use crate::evaluator::{HandCategory, HandEvaluator};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StraightConnectivity {
    None,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardTexture {
    pub is_paired: bool,
    pub is_trips: bool,
    pub is_monotone: bool,
    pub is_two_tone: bool,
    pub is_rainbow: bool,
    pub four_flush_on_board: bool,
    pub four_straight_on_board: bool,
    pub straight_connectivity: StraightConnectivity,
    pub wetness: f64,
    pub high_card: Option<Rank>,
    pub summary_vietnamese: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MadeHandDetail {
    Air = 0,
    Overcards = 1,
    UnderPair = 2,
    BottomPair = 3,
    MiddlePair = 4,
    TopPairWeakKicker = 5,
    TopPairGoodKicker = 6,
    OverPair = 7,
    TwoPair = 8,
    Trips = 9,
    Set = 10,
    Straight = 11,
    Flush = 12,
    FullHouse = 13,
    Quads = 14,
    StraightFlush = 15,
}

impl MadeHandDetail {
    pub fn vietnamese_label(self) -> &'static str {
        match self {
            MadeHandDetail::Air => "Bài yếu (Air / Mậu thầu)",
            MadeHandDetail::Overcards => "Hai lá lớn hơn mặt bàn (Overcards)",
            MadeHandDetail::UnderPair => "Đôi nhỏ hơn mặt bàn (Underpair)",
            MadeHandDetail::BottomPair => "Đôi đáy (Bottom Pair)",
            MadeHandDetail::MiddlePair => "Đôi giữa (Middle Pair)",
            MadeHandDetail::TopPairWeakKicker => "Top Pair kicker yếu",
            MadeHandDetail::TopPairGoodKicker => "Top Pair kicker mạnh (TPTK/Good)",
            MadeHandDetail::OverPair => "Overpair (Đôi tay lớn hơn mặt bàn)",
            MadeHandDetail::TwoPair => "Hai đôi (Two Pair)",
            MadeHandDetail::Trips => "Sám bài chung (Trips)",
            MadeHandDetail::Set => "Bộ ba ẩn (Set)",
            MadeHandDetail::Straight => "Sảnh (Straight)",
            MadeHandDetail::Flush => "Thùng (Flush)",
            MadeHandDetail::FullHouse => "Cù lũ (Full House)",
            MadeHandDetail::Quads => "Tứ quý (Quads)",
            MadeHandDetail::StraightFlush => "Thùng phá sảnh",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawInfo {
    pub has_flush_draw: bool,
    pub has_nut_flush_draw: bool,
    pub has_backdoor_flush: bool,
    pub has_oesd: bool,
    pub has_gutshot: bool,
    pub has_double_gutshot: bool,
    pub is_combo_draw: bool,
    pub overcard_count: u8,
    pub estimated_outs: u8,
    pub summary_vietnamese: String,
}

pub struct BoardAnalyzer;

impl BoardAnalyzer {
    pub fn analyze_board(board: &[Card]) -> BoardTexture {
        if board.is_empty() {
            return BoardTexture {
                is_paired: false,
                is_trips: false,
                is_monotone: false,
                is_two_tone: false,
                is_rainbow: true,
                four_flush_on_board: false,
                four_straight_on_board: false,
                straight_connectivity: StraightConnectivity::None,
                wetness: 0.0,
                high_card: None,
                summary_vietnamese: "Chưa chia Flop".into(),
            };
        }

        let mut rank_counts = [0u8; 15];
        let mut suit_counts = [0u8; 4];
        let mut unique_ranks: Vec<u8> = Vec::new();
        let mut high_rank = 0u8;

        for c in board {
            let r = c.rank as u8;
            rank_counts[r as usize] += 1;
            suit_counts[c.suit as usize] += 1;
            if !unique_ranks.contains(&r) {
                unique_ranks.push(r);
            }
            high_rank = high_rank.max(r);
        }
        unique_ranks.sort_unstable();

        let max_same_rank = rank_counts.iter().copied().max().unwrap_or(0);
        let max_suit = suit_counts.iter().copied().max().unwrap_or(0);

        let is_paired = max_same_rank >= 2;
        let is_trips = max_same_rank >= 3;
        let is_monotone = (max_suit >= 3 && board.len() == 3) || max_suit >= 4;
        let is_two_tone = max_suit == 2 && !is_monotone;
        let is_rainbow = max_suit == 1;
        let four_flush_on_board = max_suit >= 4;

        let mut max_in_5_window = 0u8;
        for start in 1u8..=10 {
            let mut cnt = 0u8;
            for offset in 0..5 {
                let target = if start + offset == 1 { 14 } else { start + offset };
                if unique_ranks.contains(&target) {
                    cnt += 1;
                }
            }
            max_in_5_window = max_in_5_window.max(cnt);
        }
        let four_straight_on_board = max_in_5_window >= 4;

        let mut close_gaps = 0u8;
        for pair in unique_ranks.windows(2) {
            if pair[1] - pair[0] <= 2 {
                close_gaps += 1;
            }
        }

        let straight_connectivity = if max_in_5_window >= 3 && close_gaps >= 2 {
            StraightConnectivity::High
        } else if max_in_5_window >= 3 || close_gaps >= 1 {
            StraightConnectivity::Medium
        } else if unique_ranks.len() >= 2 && (unique_ranks.last().unwrap() - unique_ranks[0] <= 5) {
            StraightConnectivity::Low
        } else {
            StraightConnectivity::None
        };

        let mut wetness: f64 = 0.15;
        if is_monotone {
            wetness += 0.35;
        } else if is_two_tone {
            wetness += 0.20;
        }
        wetness += match straight_connectivity {
            StraightConnectivity::High => 0.35,
            StraightConnectivity::Medium => 0.20,
            StraightConnectivity::Low => 0.08,
            StraightConnectivity::None => 0.0,
        };
        if is_paired {
            wetness -= 0.12;
        }
        wetness = wetness.clamp(0.0, 1.0);

        let mut tags = Vec::new();
        if wetness >= 0.62 {
            tags.push("Mặt ướt (Wet)");
        } else if wetness <= 0.30 {
            tags.push("Mặt khô (Dry)");
        } else {
            tags.push("Mặt trung tính");
        }
        if is_monotone {
            tags.push("Đồng chất (Monotone)");
        } else if is_two_tone {
            tags.push("2 lá đồng chất");
        } else if is_rainbow {
            tags.push("Cầu vồng (Rainbow)");
        }
        if is_paired {
            tags.push("Mặt đôi (Paired)");
        }
        if four_straight_on_board {
            tags.push("4 lá liền sảnh");
        }

        BoardTexture {
            is_paired,
            is_trips,
            is_monotone,
            is_two_tone,
            is_rainbow,
            four_flush_on_board,
            four_straight_on_board,
            straight_connectivity,
            wetness,
            high_card: Rank::from_u8(high_rank),
            summary_vietnamese: tags.join(" · "),
        }
    }

    pub fn classify_made_hand(hole: &[Card], board: &[Card]) -> MadeHandDetail {
        if hole.len() < 2 || board.len() < 3 {
            return MadeHandDetail::Air;
        }
        let mut all = Vec::with_capacity(hole.len() + board.len());
        all.extend_from_slice(hole);
        all.extend_from_slice(board);
        let eval = HandEvaluator::evaluate(&all);

        let mut board_ranks: Vec<u8> = board.iter().map(|c| c.rank as u8).collect();
        board_ranks.sort_unstable_by(|a, b| b.cmp(a));
        let top_board = board_ranks[0];
        let mid_board = board_ranks.get(1).copied().unwrap_or(top_board);

        let h0 = hole[0].rank as u8;
        let h1 = hole[1].rank as u8;
        let pocket_pair = h0 == h1;
        let board_is_paired = {
            let set: HashSet<u8> = board_ranks.iter().copied().collect();
            set.len() < board_ranks.len()
        };

        match eval.category {
            HandCategory::RoyalFlush | HandCategory::StraightFlush => MadeHandDetail::StraightFlush,
            HandCategory::FourOfAKind => MadeHandDetail::Quads,
            HandCategory::FullHouse => MadeHandDetail::FullHouse,
            HandCategory::Flush => MadeHandDetail::Flush,
            HandCategory::Straight => MadeHandDetail::Straight,
            HandCategory::ThreeOfAKind => {
                if pocket_pair && board_ranks.contains(&h0) {
                    MadeHandDetail::Set
                } else {
                    MadeHandDetail::Trips
                }
            }
            HandCategory::TwoPair => {
                if !pocket_pair && board_ranks.contains(&h0) && board_ranks.contains(&h1) {
                    MadeHandDetail::TwoPair
                } else if pocket_pair && h0 > top_board {
                    MadeHandDetail::OverPair
                } else if board_ranks.contains(&h0) || board_ranks.contains(&h1) {
                    let paired_rank = if board_ranks.contains(&h0) { h0 } else { h1 };
                    let kicker = if paired_rank == h0 { h1 } else { h0 };
                    if paired_rank == top_board {
                        if kicker >= 10 {
                            MadeHandDetail::TopPairGoodKicker
                        } else {
                            MadeHandDetail::TopPairWeakKicker
                        }
                    } else if paired_rank >= mid_board {
                        MadeHandDetail::MiddlePair
                    } else {
                        MadeHandDetail::BottomPair
                    }
                } else {
                    MadeHandDetail::UnderPair
                }
            }
            HandCategory::OnePair => {
                if pocket_pair {
                    if h0 > top_board {
                        MadeHandDetail::OverPair
                    } else if h0 >= mid_board {
                        MadeHandDetail::MiddlePair
                    } else {
                        MadeHandDetail::UnderPair
                    }
                } else if board_ranks.contains(&h0) || board_ranks.contains(&h1) {
                    let paired_rank = if board_ranks.contains(&h0) { h0 } else { h1 };
                    let kicker = if paired_rank == h0 { h1 } else { h0 };
                    if paired_rank == top_board {
                        let good_thresh = if board_is_paired { 10 } else { 11 };
                        if kicker >= good_thresh {
                            MadeHandDetail::TopPairGoodKicker
                        } else {
                            MadeHandDetail::TopPairWeakKicker
                        }
                    } else if paired_rank >= mid_board {
                        MadeHandDetail::MiddlePair
                    } else {
                        MadeHandDetail::BottomPair
                    }
                } else {
                    // Paired board only
                    if h0.max(h1) > top_board && h0.min(h1) > top_board {
                        MadeHandDetail::Overcards
                    } else {
                        MadeHandDetail::Air
                    }
                }
            }
            HandCategory::HighCard => {
                if h0 > top_board && h1 > top_board {
                    MadeHandDetail::Overcards
                } else {
                    MadeHandDetail::Air
                }
            }
        }
    }

    fn forms_straight(ranks: &HashSet<u8>) -> bool {
        for start in 1u8..=10 {
            let ok = (0..5).all(|off| {
                let r = if start + off == 1 { 14 } else { start + off };
                ranks.contains(&r)
            });
            if ok {
                return true;
            }
        }
        false
    }

    pub fn analyze_draws(hole: &[Card], board: &[Card], made: MadeHandDetail) -> DrawInfo {
        if hole.len() < 2 || (board.len() != 3 && board.len() != 4) {
            return DrawInfo {
                summary_vietnamese: "Không có bài chờ (đã qua River hoặc chưa có Flop)".into(),
                ..Default::default()
            };
        }

        let mut info = DrawInfo::default();
        let all: Vec<Card> = hole.iter().chain(board.iter()).copied().collect();

        // Flush draws
        for suit in Suit::ALL {
            let total_s = all.iter().filter(|c| c.suit == suit).count();
            let hole_s = hole.iter().filter(|c| c.suit == suit).count();
            if total_s == 4 && hole_s >= 1 {
                info.has_flush_draw = true;
                let hero_has_ace = hole.iter().any(|c| c.suit == suit && c.rank == Rank::Ace);
                let board_has_ace = board.iter().any(|c| c.suit == suit && c.rank == Rank::Ace);
                let hero_has_king = hole.iter().any(|c| c.suit == suit && c.rank == Rank::King);
                if hero_has_ace || (board_has_ace && hero_has_king) {
                    info.has_nut_flush_draw = true;
                }
            } else if board.len() == 3 && total_s == 3 && hole_s >= 1 {
                info.has_backdoor_flush = true;
            }
        }

        // Straight draws
        let mut straight_making_ranks = 0u8;
        if made < MadeHandDetail::Straight {
            let all_ranks: HashSet<u8> = all.iter().map(|c| c.rank as u8).collect();
            let board_ranks: HashSet<u8> = board.iter().map(|c| c.rank as u8).collect();
            let hole_ranks: HashSet<u8> = hole.iter().map(|c| c.rank as u8).collect();
            for r in 2u8..=14 {
                if all_ranks.contains(&r) {
                    continue;
                }
                let mut test_all = all_ranks.clone();
                test_all.insert(r);
                let mut test_board = board_ranks.clone();
                test_board.insert(r);
                if Self::forms_straight(&test_all)
                    && (!Self::forms_straight(&test_board) || hole_ranks.contains(&r))
                {
                    straight_making_ranks += 1;
                }
            }
            if straight_making_ranks > 2 {
                info.has_double_gutshot = true;
            } else if straight_making_ranks == 2 {
                info.has_oesd = true;
            } else if straight_making_ranks == 1 {
                info.has_gutshot = true;
            }
        }

        // Overcards
        let top_board = board.iter().map(|c| c.rank as u8).max().unwrap_or(0);
        info.overcard_count = hole.iter().filter(|c| c.rank as u8 > top_board).count() as u8;

        // Non-double-counted outs
        let mut outs = 0u8;
        if info.has_flush_draw {
            outs += 9;
        }
        if straight_making_ranks >= 2 {
            outs += if info.has_flush_draw { 6 } else { 8 };
        } else if straight_making_ranks == 1 {
            outs += if info.has_flush_draw { 3 } else { 4 };
        }
        if info.overcard_count > 0 && made < MadeHandDetail::UnderPair {
            outs += info.overcard_count * 2;
        }
        info.estimated_outs = outs;
        info.is_combo_draw = info.has_flush_draw && straight_making_ranks >= 1;

        let mut desc = Vec::new();
        if info.has_nut_flush_draw {
            desc.push("Chờ Thùng Chúa (Nut Flush Draw - 9 outs)");
        } else if info.has_flush_draw {
            desc.push("Chờ Thùng (Flush Draw - 9 outs)");
        }
        if info.has_double_gutshot {
            desc.push("Chờ Sảnh 2 đầu khe (Double Gutshot - 8 outs)");
        } else if info.has_oesd {
            desc.push("Chờ Sảnh 2 đầu (OESD - 8 outs)");
        } else if info.has_gutshot {
            desc.push("Chờ Sảnh khe (Gutshot - 4 outs)");
        }
        if info.has_backdoor_flush && !info.has_flush_draw {
            desc.push("Chờ Thùng cửa sau (Backdoor FD)");
        }
        if desc.is_empty() {
            info.summary_vietnamese = "Không có bài chờ lớn".into();
        } else {
            info.summary_vietnamese = desc.join(" + ");
        }
        info
    }
}
