use crate::card::Card;
use crate::position::{Position, TableSize};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Street {
    Preflop = 0,
    Flop = 1,
    Turn = 2,
    River = 3,
}

impl Street {
    pub fn short_name(self) -> &'static str {
        match self {
            Street::Preflop => "PREFLOP",
            Street::Flop => "FLOP",
            Street::Turn => "TURN",
            Street::River => "RIVER",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "amount", rename_all = "camelCase")]
pub enum PlayerAction {
    Fold,
    Check,
    Call,
    Bet(i64),
    Raise(i64),
    AllIn,
}

impl PlayerAction {
    pub fn short_label(self, call_amount: i64) -> String {
        match self {
            PlayerAction::Fold => "Fold".into(),
            PlayerAction::Check => "Check".into(),
            PlayerAction::Call => {
                if call_amount > 0 {
                    format!("Call ${call_amount}")
                } else {
                    "Call".into()
                }
            }
            PlayerAction::Bet(amt) => format!("Bet ${amt}"),
            PlayerAction::Raise(to) => format!("Raise ${to}"),
            PlayerAction::AllIn => "All-in".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionDisplayKind {
    Fold,
    Check,
    Call,
    Bet,
    Raise,
    AllIn,
    SmallBlind,
    BigBlind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplay {
    pub kind: ActionDisplayKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionEvent {
    pub id: Uuid,
    pub street: Street,
    pub seat_index: usize,
    pub player_name: String,
    pub position: Position,
    pub is_hero: bool,
    pub action: PlayerAction,
    pub amount_added: i64,
    pub pot_after: i64,
    pub display_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegalActions {
    pub can_fold: bool,
    pub can_check: bool,
    pub call_amount: i64,
    pub can_bet: bool,
    pub can_raise: bool,
    pub min_bet_or_raise_to: i64,
    pub max_bet_or_raise_to: i64,
    pub can_reopen_betting: bool,
}

impl LegalActions {
    pub fn can_increase_bet(&self) -> bool {
        self.can_bet || self.can_raise
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHudStats {
    pub hands_played: u32,
    pub hands_won: u32,
    pub vpip_hands: u32,
    pub pfr_hands: u32,
    pub three_bet_opps: u32,
    pub three_bet_count: u32,
    pub cbet_opps: u32,
    pub cbet_count: u32,
    pub fold_to_cbet_opps: u32,
    pub fold_to_cbet_count: u32,
    pub bets_and_raises: u32,
    pub calls: u32,
    pub saw_flop: u32,
    pub went_to_showdown: u32,
    pub won_at_showdown: u32,
}

impl PlayerHudStats {
    pub fn vpip_pct(&self) -> f64 {
        if self.hands_played == 0 {
            0.0
        } else {
            (self.vpip_hands as f64 / self.hands_played as f64) * 100.0
        }
    }

    pub fn pfr_pct(&self) -> f64 {
        if self.hands_played == 0 {
            0.0
        } else {
            (self.pfr_hands as f64 / self.hands_played as f64) * 100.0
        }
    }

    pub fn win_rate_pct(&self) -> f64 {
        if self.hands_played == 0 {
            0.0
        } else {
            (self.hands_won as f64 / self.hands_played as f64) * 100.0
        }
    }

    pub fn wtsd_pct(&self) -> f64 {
        if self.saw_flop == 0 {
            0.0
        } else {
            (self.went_to_showdown as f64 / self.saw_flop as f64) * 100.0
        }
    }

    pub fn fold_to_cbet_pct(&self) -> f64 {
        if self.fold_to_cbet_opps == 0 {
            0.0
        } else {
            (self.fold_to_cbet_count as f64 / self.fold_to_cbet_opps as f64) * 100.0
        }
    }

    pub fn aggression_factor(&self) -> f64 {
        if self.calls == 0 {
            if self.bets_and_raises > 0 {
                self.bets_and_raises as f64
            } else {
                1.0
            }
        } else {
            self.bets_and_raises as f64 / self.calls as f64
        }
    }

    pub fn compact_label(&self) -> String {
        format!("{}/{}", self.vpip_pct().round() as u32, self.pfr_pct().round() as u32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BotArchetype {
    GtoShark,
    Tag,
    Lag,
    CallingStation,
    Nit,
    Tricky,
}

#[derive(Debug, Clone, Copy)]
pub struct BotBehavioralProfile {
    pub open_looseness: f64,
    pub three_bet_bias: f64,
    pub cbet_frequency: f64,
    pub bluff_frequency: f64,
    pub call_down_looseness: f64,
    pub slowplay_prob: f64,
    pub limp_tendency: f64,
    pub hero_adapt_weight: f64,
}

impl BotArchetype {
    pub fn short_tag(self) -> &'static str {
        match self {
            BotArchetype::GtoShark => "SHARK",
            BotArchetype::Tag => "TAG",
            BotArchetype::Lag => "LAG",
            BotArchetype::CallingStation => "CS",
            BotArchetype::Nit => "NIT",
            BotArchetype::Tricky => "TRAP",
        }
    }

    pub fn profile(self) -> BotBehavioralProfile {
        match self {
            BotArchetype::GtoShark => BotBehavioralProfile {
                open_looseness: 1.14,
                three_bet_bias: 1.45,
                cbet_frequency: 0.78,
                bluff_frequency: 0.54,
                call_down_looseness: 1.04,
                slowplay_prob: 0.14,
                limp_tendency: 0.02,
                hero_adapt_weight: 0.92,
            },
            BotArchetype::Tag => BotBehavioralProfile {
                open_looseness: 1.02,
                three_bet_bias: 1.30,
                cbet_frequency: 0.74,
                bluff_frequency: 0.45,
                call_down_looseness: 0.96,
                slowplay_prob: 0.08,
                limp_tendency: 0.03,
                hero_adapt_weight: 0.65,
            },
            BotArchetype::Lag => BotBehavioralProfile {
                open_looseness: 1.52,
                three_bet_bias: 1.85,
                cbet_frequency: 0.88,
                bluff_frequency: 0.72,
                call_down_looseness: 1.18,
                slowplay_prob: 0.10,
                limp_tendency: 0.03,
                hero_adapt_weight: 0.78,
            },
            BotArchetype::CallingStation => BotBehavioralProfile {
                open_looseness: 1.28,
                three_bet_bias: 0.48,
                cbet_frequency: 0.42,
                bluff_frequency: 0.18,
                call_down_looseness: 1.65,
                slowplay_prob: 0.16,
                limp_tendency: 0.42,
                hero_adapt_weight: 0.10,
            },
            BotArchetype::Nit => BotBehavioralProfile {
                open_looseness: 0.64,
                three_bet_bias: 0.65,
                cbet_frequency: 0.56,
                bluff_frequency: 0.16,
                call_down_looseness: 0.70,
                slowplay_prob: 0.05,
                limp_tendency: 0.08,
                hero_adapt_weight: 0.25,
            },
            BotArchetype::Tricky => BotBehavioralProfile {
                open_looseness: 1.24,
                three_bet_bias: 1.50,
                cbet_frequency: 0.72,
                bluff_frequency: 0.62,
                call_down_looseness: 1.12,
                slowplay_prob: 0.24,
                limp_tendency: 0.14,
                hero_adapt_weight: 0.70,
            },
        }
    }

    pub fn default_roster() -> [(&'static str, BotArchetype); 9] {
        [
            ("Tuấn Shark", BotArchetype::GtoShark),
            ("Lan TAG", BotArchetype::Tag),
            ("Hùng LAG", BotArchetype::Lag),
            ("Nam Station", BotArchetype::CallingStation),
            ("Khoa Nit", BotArchetype::Nit),
            ("Vy Trap", BotArchetype::Tricky),
            ("Đức Pro", BotArchetype::GtoShark),
            ("Bảo Loose", BotArchetype::CallingStation),
            ("Minh Solid", BotArchetype::Tag),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub seat_index: usize,
    pub user_id: Option<String>,
    pub name: String,
    pub is_hero: bool,
    pub is_human: bool,
    pub is_connected: bool,
    pub archetype: Option<BotArchetype>,
    pub position: Position,
    pub chips: i64,
    pub total_buy_in_chips: i64,
    pub buy_in_count: u32,
    pub hole_cards: Vec<Card>,
    pub current_street_bet: i64,
    pub total_hand_contribution: i64,
    pub is_folded: bool,
    pub is_all_in: bool,
    pub is_sitting_out: bool,
    pub revealed_at_showdown: bool,
    pub last_action: Option<ActionDisplay>,
    pub hud: PlayerHudStats,
    pub hand_vpip_recorded: bool,
    pub hand_pfr_recorded: bool,
}

impl Player {
    pub fn can_act_in_betting_round(&self) -> bool {
        !self.is_sitting_out && !self.is_folded && !self.is_all_in && self.chips > 0
    }

    pub fn is_active_in_hand(&self) -> bool {
        !self.is_sitting_out && !self.is_folded
    }

    pub fn net_profit_chips(&self) -> i64 {
        self.chips - self.total_buy_in_chips
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrillMode {
    StandardCash,
    PreflopFullRing,
    Facing3Bet,
    CbetSpot,
    MultiwayPot,
    ShortStack,
}

impl Default for DrillMode {
    fn default() -> Self {
        DrillMode::StandardCash
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BotSpeed {
    Slow,
    Normal,
    Fast,
    Instant,
}

impl Default for BotSpeed {
    fn default() -> Self {
        BotSpeed::Normal
    }
}

impl BotSpeed {
    pub fn speed_multiplier(self) -> f64 {
        match self {
            BotSpeed::Slow => 1.30,
            BotSpeed::Normal => 0.90,
            BotSpeed::Fast => 0.50,
            BotSpeed::Instant => 0.12,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BotAggressionLevel {
    Balanced,
    AggressiveBluff,
    Maniac,
}

impl Default for BotAggressionLevel {
    fn default() -> Self {
        BotAggressionLevel::AggressiveBluff
    }
}

impl BotAggressionLevel {
    pub fn bluff_multiplier(self) -> f64 {
        match self {
            BotAggressionLevel::Balanced => 0.85,
            BotAggressionLevel::AggressiveBluff => 1.35,
            BotAggressionLevel::Maniac => 1.80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BotThinkingMode {
    FastHeuristic,
    SmartHybrid,
    FullProAI,
}

impl Default for BotThinkingMode {
    fn default() -> Self {
        BotThinkingMode::SmartHybrid
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CoachDisplayMode {
    GuidedLive,
    ExamMode,
}

impl Default for CoachDisplayMode {
    fn default() -> Self {
        CoachDisplayMode::GuidedLive
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableConceptTheme {
    MonteCarloEmerald,
    MacauCrimson,
    MonacoMidnight,
}

impl Default for TableConceptTheme {
    fn default() -> Self {
        TableConceptTheme::MonteCarloEmerald
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CardDeckStyle {
    RoyalVelvet,
    ObsidianGold,
    ClassicTournament,
}

impl Default for CardDeckStyle {
    fn default() -> Self {
        CardDeckStyle::RoyalVelvet
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppThemeMode {
    Dark,
    Light,
    System,
}

impl Default for AppThemeMode {
    fn default() -> Self {
        AppThemeMode::Dark
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppLanguage {
    Vi,
    En,
    Ja,
    Zh,
}

impl Default for AppLanguage {
    fn default() -> Self {
        AppLanguage::Vi
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameConfig {
    pub language: AppLanguage,
    pub theme_mode: AppThemeMode,
    pub table_concept: TableConceptTheme,
    pub card_deck_style: CardDeckStyle,
    pub table_size: TableSize,
    pub drill_mode: DrillMode,
    pub bot_speed: BotSpeed,
    pub bot_aggression: BotAggressionLevel,
    pub bot_thinking_mode: BotThinkingMode,
    pub coach_mode: CoachDisplayMode,
    pub four_color_deck: bool,
    pub show_bot_archetypes: bool,
    pub show_bot_hud: bool,
    pub auto_rebuy_bots: bool,
    pub auto_deal_next_hand: bool,
    pub sound_enabled: bool,
    pub reveal_bot_cards_at_end: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            language: AppLanguage::Vi,
            theme_mode: AppThemeMode::Dark,
            table_concept: TableConceptTheme::MonteCarloEmerald,
            card_deck_style: CardDeckStyle::RoyalVelvet,
            table_size: TableSize::Nine,
            drill_mode: DrillMode::StandardCash,
            bot_speed: BotSpeed::Normal,
            bot_aggression: BotAggressionLevel::AggressiveBluff,
            bot_thinking_mode: BotThinkingMode::SmartHybrid,
            coach_mode: CoachDisplayMode::GuidedLive,
            four_color_deck: true,
            show_bot_archetypes: true,
            show_bot_hud: true,
            auto_rebuy_bots: true,
            auto_deal_next_hand: false,
            sound_enabled: true,
            reveal_bot_cards_at_end: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WinnerPayout {
    pub seat_index: usize,
    pub player_name: String,
    pub amount_won_chips: i64,
    pub hand_description: String,
    pub best_five_card_ids: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GradeRating {
    Optimal,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl GradeRating {
    pub fn badge_text(self) -> &'static str {
        match self {
            GradeRating::Optimal => "Chuẩn GTO",
            GradeRating::Good => "Tốt",
            GradeRating::Inaccuracy => "Hơi lệch",
            GradeRating::Mistake => "Sai lầm",
            GradeRating::Blunder => "Mất EV nặng",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionGrade {
    pub id: Uuid,
    pub street: Street,
    pub chosen_action: PlayerAction,
    pub recommended_action: PlayerAction,
    pub rating: GradeRating,
    pub ev_loss_chips: f64,
    pub ev_loss_bb: f64,
    pub ev_loss_vnd: i64,
    pub feedback_vietnamese: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealedHand {
    pub seat_index: usize,
    pub player_name: String,
    pub position: Position,
    pub hole_cards: Vec<Card>,
    pub hand_description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckReveal {
    pub hand_number: u64,
    pub server_salt: String,
    pub deck_order_csv: String,
    pub commitment_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandRecord {
    pub id: Uuid,
    pub hand_number: u64,
    pub timestamp: DateTime<Utc>,
    pub table_size: usize,
    pub hero_position: Position,
    pub hero_cards: Vec<Card>,
    pub community_cards: Vec<Card>,
    pub total_pot_chips: i64,
    pub hero_net_chips: i64,
    pub winners: Vec<WinnerPayout>,
    pub revealed_hands: Vec<RevealedHand>,
    pub action_log: Vec<ActionEvent>,
    pub hero_grades: Vec<DecisionGrade>,
    pub summary_insight: String,
    pub deck_reveal: Option<DeckReveal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BankrollPoint {
    pub hand_number: u64,
    pub cumulative_net_chips: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWinrateRecord {
    pub id: String,
    pub name: String,
    pub archetype_tag: String,
    pub is_hero: bool,
    pub hands_played: u32,
    pub hands_won: u32,
    pub net_chips: i64,
}

impl PlayerWinrateRecord {
    pub fn win_rate_pct(&self) -> f64 {
        if self.hands_played == 0 {
            0.0
        } else {
            (self.hands_won as f64 / self.hands_played as f64) * 100.0
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
    pub total_hands: u32,
    pub hero_net_chips: i64,
    pub hero_hud: PlayerHudStats,
    pub decision_grades: Vec<DecisionGrade>,
    pub bankroll_history: Vec<BankrollPoint>,
    pub player_winrates: Vec<PlayerWinrateRecord>,
    pub completed_lesson_ids: Vec<String>,
}

impl SessionStats {
    pub fn optimal_or_good_rate_pct(&self) -> f64 {
        if self.decision_grades.is_empty() {
            return 0.0;
        }
        let good = self
            .decision_grades
            .iter()
            .filter(|g| matches!(g.rating, GradeRating::Optimal | GradeRating::Good))
            .count();
        (good as f64 / self.decision_grades.len() as f64) * 100.0
    }

    pub fn bb_per_100(&self) -> f64 {
        if self.total_hands == 0 {
            return 0.0;
        }
        (self.hero_net_chips as f64 / 10.0) / (self.total_hands as f64) * 100.0
    }
}
