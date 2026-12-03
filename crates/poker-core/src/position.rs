use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableSize {
    #[serde(rename = "8")]
    Eight = 8,
    #[serde(rename = "9")]
    Nine = 9,
    #[serde(rename = "10")]
    Ten = 10,
}

impl Default for TableSize {
    fn default() -> Self {
        TableSize::Nine
    }
}

impl TableSize {
    pub fn count(self) -> usize {
        self as usize
    }

    pub fn from_usize(n: usize) -> Self {
        match n {
            8 => TableSize::Eight,
            10 => TableSize::Ten,
            _ => TableSize::Nine,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Position {
    #[serde(rename = "UTG")]
    Utg,
    #[serde(rename = "UTG+1")]
    Utg1,
    #[serde(rename = "UTG+2")]
    Utg2,
    #[serde(rename = "MP")]
    Mp,
    #[serde(rename = "LJ")]
    Lj,
    #[serde(rename = "HJ")]
    Hj,
    #[serde(rename = "CO")]
    Co,
    #[serde(rename = "BTN")]
    Btn,
    #[serde(rename = "SB")]
    Sb,
    #[serde(rename = "BB")]
    Bb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PositionGroup {
    Early,
    Middle,
    Late,
    Blinds,
}

impl Position {
    pub fn short_name(self) -> &'static str {
        match self {
            Position::Utg => "UTG",
            Position::Utg1 => "UTG+1",
            Position::Utg2 => "UTG+2",
            Position::Mp => "MP",
            Position::Lj => "LJ",
            Position::Hj => "HJ",
            Position::Co => "CO",
            Position::Btn => "BTN",
            Position::Sb => "SB",
            Position::Bb => "BB",
        }
    }

    pub fn vietnamese_description(self) -> &'static str {
        match self {
            Position::Utg => "Đầu bàn (UTG) — Cần range cực chặt vì còn nhiều người sau",
            Position::Utg1 => "Đầu bàn (UTG+1) — Vẫn rất sớm, ưu tiên bài mạnh",
            Position::Utg2 => "Đầu bàn (UTG+2) — Mở thêm một chút suited broadways/pairs",
            Position::Mp => "Giữa bàn (MP) — Bắt đầu mở rộng suited connectors",
            Position::Lj => "Lojack (LJ) — Giữa bàn, cân bằng value & suited draws",
            Position::Hj => "Hijack (HJ) — Chuẩn bị vào vùng cướp blind",
            Position::Co => "Cutoff (CO) — Vị trí rất tốt để cướp blind và 3-bet",
            Position::Btn => "Nút Dealer (BTN) — Vị trí đẹp nhất trên bàn, luôn đánh cuối sau Flop",
            Position::Sb => "Small Blind (SB) — Bất lợi vị trí sau Flop, nên 3-bet hoặc fold",
            Position::Bb => "Big Blind (BB) — Được giảm giá pot odds để phòng thủ trước open nhỏ",
        }
    }

    pub fn group(self) -> PositionGroup {
        match self {
            Position::Utg | Position::Utg1 | Position::Utg2 => PositionGroup::Early,
            Position::Mp | Position::Lj | Position::Hj => PositionGroup::Middle,
            Position::Co | Position::Btn => PositionGroup::Late,
            Position::Sb | Position::Bb => PositionGroup::Blinds,
        }
    }

    pub fn postflop_order_rank(self) -> u8 {
        match self {
            Position::Sb => 0,
            Position::Bb => 1,
            Position::Utg => 2,
            Position::Utg1 => 3,
            Position::Utg2 => 4,
            Position::Mp => 5,
            Position::Lj => 6,
            Position::Hj => 7,
            Position::Co => 8,
            Position::Btn => 9,
        }
    }

    pub fn is_in_position(self, vs: Position) -> bool {
        self.postflop_order_rank() > vs.postflop_order_rank()
    }

    pub fn positions_clockwise_from_button(player_count: usize) -> Vec<Position> {
        use Position::*;
        match player_count {
            0 => vec![],
            1 => vec![Btn],
            2 => vec![Btn, Bb],
            3 => vec![Btn, Sb, Bb],
            4 => vec![Btn, Sb, Bb, Co],
            5 => vec![Btn, Sb, Bb, Utg, Co],
            6 => vec![Btn, Sb, Bb, Utg, Hj, Co],
            7 => vec![Btn, Sb, Bb, Utg, Lj, Hj, Co],
            8 => vec![Btn, Sb, Bb, Utg, Utg1, Lj, Hj, Co],
            9 => vec![Btn, Sb, Bb, Utg, Utg1, Utg2, Lj, Hj, Co],
            _ => vec![Btn, Sb, Bb, Utg, Utg1, Utg2, Mp, Lj, Hj, Co],
        }
    }

    pub fn rfi_positions(table_size: TableSize) -> Vec<Position> {
        use Position::*;
        match table_size {
            TableSize::Eight => vec![Utg, Utg1, Lj, Hj, Co, Btn, Sb],
            TableSize::Nine => vec![Utg, Utg1, Utg2, Lj, Hj, Co, Btn, Sb],
            TableSize::Ten => vec![Utg, Utg1, Utg2, Mp, Lj, Hj, Co, Btn, Sb],
        }
    }
}
