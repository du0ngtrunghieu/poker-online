use crate::card::{Card, Deck, PokerCurrency, SeededRng};
use crate::evaluator::HandEvaluator;
use crate::models::{
    ActionDisplay, ActionDisplayKind, ActionEvent, BotArchetype, DeckReveal, DrillMode,
    LegalActions, Player, PlayerAction, PlayerHudStats, RevealedHand, Street, WinnerPayout,
};
use crate::opponent_model::OpponentRangeModel;
use crate::position::{Position, TableSize};
use crate::pot::{PotManager, PotSlice};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomTrainingScenario {
    pub id: String,
    pub source: String,
    pub title: String,
    pub description: String,
    pub coach_goal: String,
    pub hero_position: Position,
    pub hero_card_notations: Vec<String>,
    pub board_notations: Vec<String>,
    pub opponent_count: usize,
    pub pot_chips: i64,
    pub villain_bet_chips: i64,
    pub hero_stack_chips: i64,
}

impl CustomTrainingScenario {
    pub fn parsed_cards(&self) -> Option<(Vec<Card>, Vec<Card>)> {
        let hero: Option<Vec<Card>> = self
            .hero_card_notations
            .iter()
            .map(|s| Card::from_notation(s))
            .collect();
        let board: Option<Vec<Card>> = self
            .board_notations
            .iter()
            .map(|s| Card::from_notation(s))
            .collect();
        let (hero, board) = (hero?, board?);
        if hero.len() != 2 || !matches!(board.len(), 0 | 3 | 4 | 5) {
            return None;
        }
        if self.opponent_count < 1 || self.opponent_count > 8 || self.hero_stack_chips < 50 {
            return None;
        }
        let mut seen = HashSet::new();
        for c in hero.iter().chain(board.iter()) {
            if !seen.insert(c.id) {
                return None;
            }
        }
        Some((hero, board))
    }

    pub fn is_valid_playable(&self) -> bool {
        self.parsed_cards().is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    pub hand_number: u64,
    pub table_size: TableSize,
    pub small_blind: i64,
    pub big_blind: i64,
    pub street: Street,
    pub players: Vec<Player>,
    pub community_cards: Vec<Card>,
    pub committed_pot: i64,
    pub current_street_bet: i64,
    pub last_full_raise_size: i64,
    pub button_seat_index: usize,
    pub small_blind_seat_index: usize,
    pub big_blind_seat_index: usize,
    pub current_actor_seat_index: Option<usize>,
    pub acted_since_last_full_raise: HashSet<usize>,
    pub preflop_raise_count: u32,
    pub preflop_aggressor_seat: Option<usize>,
    pub street_first_aggressor_seat: Option<usize>,
    pub cbet_occurred_this_hand: bool,
    pub is_hand_finished: bool,
    pub is_runout_pending: bool,
    pub action_seq: u64,
    pub action_log: Vec<ActionEvent>,
    pub winners: Vec<WinnerPayout>,
    pub hand_summary_insight: String,
    pub deck_commitment: String,
    pub deck_reveal: Option<DeckReveal>,
}

impl GameState {
    pub fn total_pot(&self) -> i64 {
        let street_sum: i64 = self.players.iter().map(|p| p.current_street_bet).sum();
        self.committed_pot + street_sum
    }

    pub fn current_pots(&self) -> Vec<PotSlice> {
        let contribs: HashMap<usize, i64> = self
            .players
            .iter()
            .map(|p| (p.seat_index, p.total_hand_contribution))
            .collect();
        let folded: HashSet<usize> = self
            .players
            .iter()
            .filter(|p| p.is_folded || p.is_sitting_out)
            .map(|p| p.seat_index)
            .collect();
        PotManager::build_pots(&contribs, &folded)
    }

    pub fn player(&self, seat_index: usize) -> Option<&Player> {
        self.players.iter().find(|p| p.seat_index == seat_index)
    }

    pub fn player_mut(&mut self, seat_index: usize) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.seat_index == seat_index)
    }

    pub fn active_non_folded_players(&self) -> Vec<&Player> {
        self.players
            .iter()
            .filter(|p| p.is_active_in_hand())
            .collect()
    }

    pub fn players_able_to_act(&self) -> Vec<&Player> {
        self.players
            .iter()
            .filter(|p| p.can_act_in_betting_round())
            .collect()
    }

    pub fn hero(&self) -> Option<&Player> {
        self.players.iter().find(|p| p.is_hero)
    }

    /// Strict anti-cheat per-seat sanitization:
    /// Never leaks any opponent hole cards unless `revealed_at_showdown == true`.
    /// Also never leaks undealt deck reveal before `is_hand_finished == true`.
    pub fn masked_for_seat(&self, viewer_seat_index: Option<usize>) -> GameState {
        let mut copy = self.clone();
        for p in &mut copy.players {
            let is_viewer = viewer_seat_index == Some(p.seat_index);
            if !is_viewer && !p.revealed_at_showdown {
                p.hole_cards.clear();
            }
        }
        if !copy.is_hand_finished {
            copy.deck_reveal = None;
        }
        copy
    }

    pub fn total_chips_in_system(&self) -> i64 {
        let stacks: i64 = self.players.iter().map(|p| p.chips).sum();
        stacks + self.total_pot()
    }

    pub fn total_buy_ins_in_system(&self) -> i64 {
        self.players.iter().map(|p| p.total_buy_in_chips).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandTransition {
    NextActor(usize),
    StreetAdvanced(Street),
    RunoutRequired,
    HandFinished,
}

#[derive(Debug, Clone)]
pub struct PokerEngine {
    pub state: GameState,
    pub range_model: OpponentRangeModel,
    deck: Deck,
    server_salt: String,
    seed: Option<u64>,
    curate_rng: SeededRng,
}

impl PokerEngine {
    pub fn new(table_size: TableSize, hero_name: &str, seed: Option<u64>) -> Self {
        let roster = BotArchetype::default_roster();
        let n = table_size.count();
        let mut players = Vec::with_capacity(n);

        for seat in 0..n {
            if seat == 0 {
                players.push(Player {
                    seat_index: 0,
                    user_id: None,
                    name: hero_name.to_string(),
                    is_hero: true,
                    is_human: true,
                    is_connected: true,
                    archetype: None,
                    position: Position::Btn,
                    chips: PokerCurrency::BUY_IN_CHIPS,
                    total_buy_in_chips: PokerCurrency::BUY_IN_CHIPS,
                    buy_in_count: 1,
                    hole_cards: vec![],
                    current_street_bet: 0,
                    total_hand_contribution: 0,
                    is_folded: false,
                    is_all_in: false,
                    is_sitting_out: false,
                    revealed_at_showdown: false,
                    last_action: None,
                    hud: PlayerHudStats::default(),
                    hand_vpip_recorded: false,
                    hand_pfr_recorded: false,
                });
            } else {
                let (bname, arch) = roster[(seat - 1) % roster.len()];
                players.push(Player {
                    seat_index: seat,
                    user_id: None,
                    name: bname.to_string(),
                    is_hero: false,
                    is_human: false,
                    is_connected: true,
                    archetype: Some(arch),
                    position: Position::Utg,
                    chips: PokerCurrency::BUY_IN_CHIPS,
                    total_buy_in_chips: PokerCurrency::BUY_IN_CHIPS,
                    buy_in_count: 1,
                    hole_cards: vec![],
                    current_street_bet: 0,
                    total_hand_contribution: 0,
                    is_folded: false,
                    is_all_in: false,
                    is_sitting_out: false,
                    revealed_at_showdown: false,
                    last_action: None,
                    hud: PlayerHudStats::default(),
                    hand_vpip_recorded: false,
                    hand_pfr_recorded: false,
                });
            }
        }

        let deck = match seed {
            Some(s) => Deck::new_shuffled_seeded(s),
            None => Deck::new_shuffled_crypto(),
        };

        let state = GameState {
            hand_number: 0,
            table_size,
            small_blind: PokerCurrency::SMALL_BLIND,
            big_blind: PokerCurrency::BIG_BLIND,
            street: Street::Preflop,
            players,
            community_cards: vec![],
            committed_pot: 0,
            current_street_bet: 0,
            last_full_raise_size: PokerCurrency::BIG_BLIND,
            button_seat_index: 0,
            small_blind_seat_index: 1 % n,
            big_blind_seat_index: 2 % n,
            current_actor_seat_index: None,
            acted_since_last_full_raise: HashSet::new(),
            preflop_raise_count: 0,
            preflop_aggressor_seat: None,
            street_first_aggressor_seat: None,
            cbet_occurred_this_hand: false,
            is_hand_finished: true,
            is_runout_pending: false,
            action_seq: 0,
            action_log: vec![],
            winners: vec![],
            hand_summary_insight: String::new(),
            deck_commitment: String::new(),
            deck_reveal: None,
        };

        Self {
            state,
            range_model: OpponentRangeModel::default(),
            deck,
            server_salt: String::new(),
            seed,
            curate_rng: SeededRng::new(seed.unwrap_or(0xA1B2C3D4E5F60718)),
        }
    }

    pub fn configure_seat_as_human(&mut self, seat_index: usize, user_id: String, name: String) {
        if let Some(p) = self.state.player_mut(seat_index) {
            p.user_id = Some(user_id);
            p.name = name;
            p.is_human = true;
            p.is_connected = true;
            p.archetype = None;
            if p.chips <= 0 {
                p.chips = PokerCurrency::BUY_IN_CHIPS;
                p.total_buy_in_chips += PokerCurrency::BUY_IN_CHIPS;
                p.buy_in_count += 1;
            }
            p.is_sitting_out = false;
        }
    }

    pub fn configure_seat_as_bot(&mut self, seat_index: usize) {
        let roster = BotArchetype::default_roster();
        let (bname, arch) = roster[seat_index.saturating_sub(1) % roster.len()];
        let fallback_name = if seat_index == 0 { "Tuấn Shark" } else { bname };
        let fallback_arch = if seat_index == 0 { BotArchetype::GtoShark } else { arch };
        if let Some(p) = self.state.player_mut(seat_index) {
            p.user_id = None;
            p.name = fallback_name.to_string();
            p.is_human = false;
            p.is_hero = false;
            p.is_connected = true;
            p.archetype = Some(fallback_arch);
        }
    }

    pub fn rebuy_seat(&mut self, seat_index: usize, top_up_only: bool) -> bool {
        if let Some(p) = self.state.player_mut(seat_index) {
            if top_up_only {
                if p.chips < PokerCurrency::BUY_IN_CHIPS {
                    let add = PokerCurrency::BUY_IN_CHIPS - p.chips;
                    p.chips += add;
                    p.total_buy_in_chips += add;
                    p.is_sitting_out = false;
                    return true;
                }
                return false;
            } else {
                p.chips += PokerCurrency::BUY_IN_CHIPS;
                p.total_buy_in_chips += PokerCurrency::BUY_IN_CHIPS;
                p.buy_in_count += 1;
                p.is_sitting_out = false;
                return true;
            }
        }
        false
    }

    fn compute_deck_commitment(hand_number: u64, deck_csv: &str, salt: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{hand_number}:{deck_csv}:{salt}").as_bytes());
        hex::encode(hasher.finalize())
    }

    fn generate_salt(&mut self) -> String {
        if let Some(s) = self.seed {
            let mut rng = SeededRng::new(s.wrapping_mul(31).wrapping_add(self.state.hand_number));
            format!("{:016x}{:016x}", rng.next_u64(), rng.next_u64())
        } else {
            let mut buf = [0u8; 16];
            rand::rngs::OsRng.fill_bytes(&mut buf);
            hex::encode(buf)
        }
    }

    pub fn start_new_hand(&mut self, drill_mode: DrillMode, auto_rebuy_bots: bool) {
        // 1. Pre-hand stack prep
        for p in &mut self.state.players {
            if auto_rebuy_bots
                && !p.is_human
                && !p.is_sitting_out
                && p.chips < self.state.big_blind * 10
            {
                p.chips += PokerCurrency::BUY_IN_CHIPS;
                p.total_buy_in_chips += PokerCurrency::BUY_IN_CHIPS;
                p.buy_in_count += 1;
            }
            if !p.is_sitting_out
                && drill_mode == DrillMode::ShortStack
                && (p.chips > 350 || p.chips < 150)
            {
                let choices = [200i64, 250, 300, 350];
                let target = choices[self.curate_rng.next_usize(choices.len())];
                let diff = target - p.chips;
                p.chips = target;
                p.total_buy_in_chips += diff;
            }
            p.hole_cards.clear();
            p.current_street_bet = 0;
            p.total_hand_contribution = 0;
            p.is_all_in = false;
            p.revealed_at_showdown = false;
            p.last_action = None;
            p.hand_vpip_recorded = false;
            p.hand_pfr_recorded = false;
            if p.chips <= 0 || p.is_sitting_out {
                p.is_sitting_out = true;
                p.is_folded = true;
            } else {
                p.is_sitting_out = false;
                p.is_folded = false;
            }
        }

        let active_seats: Vec<usize> = self
            .state
            .players
            .iter()
            .filter(|p| !p.is_sitting_out)
            .map(|p| p.seat_index)
            .collect();

        if active_seats.len() < 2 {
            self.state.is_hand_finished = true;
            self.state.is_runout_pending = false;
            self.state.current_actor_seat_index = None;
            return;
        }

        self.state.hand_number += 1;
        self.state.street = Street::Preflop;
        self.state.community_cards.clear();
        self.state.committed_pot = 0;
        self.state.current_street_bet = 0;
        self.state.last_full_raise_size = self.state.big_blind;
        self.state.acted_since_last_full_raise.clear();
        self.state.preflop_raise_count = 0;
        self.state.preflop_aggressor_seat = None;
        self.state.street_first_aggressor_seat = None;
        self.state.cbet_occurred_this_hand = false;
        self.state.is_hand_finished = false;
        self.state.is_runout_pending = false;
        self.state.action_seq = 0;
        self.state.action_log.clear();
        self.state.winners.clear();
        self.state.hand_summary_insight.clear();
        self.state.deck_reveal = None;

        // Shuffle & compute provably-fair commitment BEFORE dealing
        self.deck = match self.seed {
            Some(s) => Deck::new_shuffled_seeded(s.wrapping_add(self.state.hand_number)),
            None => Deck::new_shuffled_crypto(),
        };
        self.server_salt = self.generate_salt();
        let deck_csv = self.deck.initial_order_notations().join(",");
        self.state.deck_commitment =
            Self::compute_deck_commitment(self.state.hand_number, &deck_csv, &self.server_salt);

        // Button rotation
        if self.state.hand_number == 1 {
            if !active_seats.contains(&self.state.button_seat_index) {
                self.state.button_seat_index = active_seats[0];
            }
        } else {
            self.state.button_seat_index =
                Self::next_seat_after(self.state.button_seat_index, &active_seats);
        }

        let ordered_from_btn =
            Self::seats_clockwise_from(self.state.button_seat_index, &active_seats);
        let positions = Position::positions_clockwise_from_button(ordered_from_btn.len());
        for (&seat, &pos) in ordered_from_btn.iter().zip(positions.iter()) {
            if let Some(p) = self.state.player_mut(seat) {
                p.position = pos;
                p.hud.hands_played += 1;
            }
        }

        // Blind seats (Heads-up: BTN = SB, other = BB)
        let (sb_seat, bb_seat) = if ordered_from_btn.len() == 2 {
            (ordered_from_btn[0], ordered_from_btn[1])
        } else {
            (ordered_from_btn[1], ordered_from_btn[2])
        };
        self.state.small_blind_seat_index = sb_seat;
        self.state.big_blind_seat_index = bb_seat;

        let sb_posted = self.post_blind(sb_seat, self.state.small_blind, true);
        let bb_posted = self.post_blind(bb_seat, self.state.big_blind, false);
        self.state.current_street_bet = sb_posted.max(bb_posted);
        self.state.last_full_raise_size = self.state.big_blind;

        // Optional curated Hero hand for drill modes
        let mut curated_hero_seat = None;
        if drill_mode != DrillMode::StandardCash
            && drill_mode != DrillMode::ShortStack
            && self.curate_rng.next_f64() < 0.78
        {
            if let Some(hero_seat) = self
                .state
                .players
                .iter()
                .find(|p| p.is_hero && !p.is_sitting_out)
                .map(|p| p.seat_index)
            {
                if let Some(cards) = self.pick_curated_hand(drill_mode) {
                    self.deck.remove_cards(&cards);
                    if let Some(p) = self.state.player_mut(hero_seat) {
                        p.hole_cards = cards;
                    }
                    curated_hero_seat = Some(hero_seat);
                }
            }
        }

        // Deal 2 hole cards clockwise from button
        for &seat in &ordered_from_btn {
            if curated_hero_seat == Some(seat) {
                continue;
            }
            let drawn = self.deck.draw_n(2);
            if let Some(p) = self.state.player_mut(seat) {
                p.hole_cards = drawn;
            }
        }

        self.range_model.reset_for_players(&self.state.players);

        // First preflop actor
        let first_seat_start = if ordered_from_btn.len() == 2 {
            sb_seat
        } else {
            Self::next_seat_after(bb_seat, &active_seats)
        };
        self.state.current_actor_seat_index = self.first_actionable_seat(first_seat_start);
        if self.state.current_actor_seat_index.is_none() {
            self.state.is_runout_pending = true;
        }
    }

    fn pick_curated_hand(&mut self, drill: DrillMode) -> Option<Vec<Card>> {
        let pool: &[(&str, &str)] = match drill {
            DrillMode::Facing3Bet => &[
                ("Ad", "Kc"),
                ("Qs", "Qd"),
                ("Jh", "Jd"),
                ("As", "Qs"),
                ("Kh", "Qh"),
                ("Ts", "Td"),
                ("As", "5s"),
            ],
            DrillMode::CbetSpot => &[
                ("Ac", "Kd"),
                ("Kc", "Qc"),
                ("Js", "Ts"),
                ("9h", "8h"),
                ("Qd", "Jd"),
                ("As", "Jh"),
            ],
            DrillMode::MultiwayPot => &[
                ("7c", "7d"),
                ("8s", "7s"),
                ("Th", "9h"),
                ("As", "Qs"),
                ("Ks", "Js"),
                ("6h", "6d"),
            ],
            DrillMode::PreflopFullRing => &[
                ("As", "Ks"),
                ("Ah", "Qd"),
                ("Kd", "Qd"),
                ("Jc", "Tc"),
                ("9s", "9d"),
                ("As", "5s"),
                ("Qh", "Jh"),
            ],
            _ => return None,
        };
        let (a, b) = pool[self.curate_rng.next_usize(pool.len())];
        Some(vec![Card::from_notation(a)?, Card::from_notation(b)?])
    }

    pub fn start_custom_scenario(&mut self, scenario: &CustomTrainingScenario) -> bool {
        let Some((hero_cards, board_cards)) = scenario.parsed_cards() else {
            return false;
        };

        let n = self.state.players.len();
        let hero_idx = self
            .state
            .players
            .iter()
            .position(|p| p.is_hero)
            .unwrap_or(0);
        let positions = Position::positions_clockwise_from_button(n);
        let desired_offset = positions
            .iter()
            .position(|&p| p == scenario.hero_position)
            .unwrap_or(0);
        let btn_seat = (hero_idx + n - desired_offset) % n;

        self.state.hand_number += 1;
        self.state.button_seat_index = btn_seat;
        self.state.committed_pot = 0;
        self.state.current_street_bet = 0;
        self.state.last_full_raise_size = self.state.big_blind;
        self.state.acted_since_last_full_raise.clear();
        self.state.preflop_raise_count = if board_cards.is_empty() && scenario.villain_bet_chips > 0 {
            1
        } else {
            0
        };
        self.state.preflop_aggressor_seat = None;
        self.state.street_first_aggressor_seat = None;
        self.state.cbet_occurred_this_hand = false;
        self.state.is_hand_finished = false;
        self.state.is_runout_pending = false;
        self.state.action_seq = 0;
        self.state.action_log.clear();
        self.state.winners.clear();
        self.state.hand_summary_insight.clear();
        self.state.deck_reveal = None;
        self.state.street = match board_cards.len() {
            3 => Street::Flop,
            4 => Street::Turn,
            5 => Street::River,
            _ => Street::Preflop,
        };
        self.state.community_cards = board_cards.clone();

        self.deck = Deck::new_shuffled_crypto();
        self.server_salt = self.generate_salt();
        let deck_csv = self.deck.initial_order_notations().join(",");
        self.state.deck_commitment =
            Self::compute_deck_commitment(self.state.hand_number, &deck_csv, &self.server_salt);

        let mut remove = hero_cards.clone();
        remove.extend_from_slice(&board_cards);
        self.deck.remove_cards(&remove);

        let all_seats: Vec<usize> = (0..n).collect();
        let ordered = Self::seats_clockwise_from(btn_seat, &all_seats);
        for (&seat, &pos) in ordered.iter().zip(positions.iter()) {
            if let Some(p) = self.state.player_mut(seat) {
                p.position = pos;
                p.hole_cards.clear();
                p.current_street_bet = 0;
                p.total_hand_contribution = 0;
                p.is_folded = true;
                p.is_all_in = false;
                p.is_sitting_out = false;
                p.revealed_at_showdown = false;
                p.last_action = None;
            }
        }

        // Choose active villains
        let mut active_seats = vec![hero_idx];
        for &seat in &ordered {
            if seat != hero_idx && active_seats.len() < scenario.opponent_count + 1 {
                active_seats.push(seat);
            }
        }

        let pot_total = scenario.pot_chips.max(15);
        let per_player_base = pot_total / active_seats.len() as i64;
        let rem = pot_total % active_seats.len() as i64;

        for (i, &seat) in active_seats.iter().enumerate() {
            let contrib = per_player_base + if (i as i64) < rem { 1 } else { 0 };
            if let Some(p) = self.state.player_mut(seat) {
                p.is_folded = false;
                let target_stack = if seat == hero_idx {
                    scenario.hero_stack_chips
                } else {
                    PokerCurrency::BUY_IN_CHIPS.max(scenario.hero_stack_chips)
                };
                let old_total = p.chips;
                p.chips = (target_stack - contrib).max(50);
                p.total_buy_in_chips += (p.chips + contrib) - old_total;
                p.total_hand_contribution = contrib;
                p.hole_cards = if seat == hero_idx {
                    hero_cards.clone()
                } else {
                    self.deck.draw_n(2)
                };
            }
        }
        self.state.committed_pot = pot_total;

        // Villain bet if specified
        if scenario.villain_bet_chips > 0 {
            if let Some(&villain_seat) = active_seats.iter().find(|&&s| s != hero_idx) {
                let bet = scenario
                    .villain_bet_chips
                    .min(self.state.player(villain_seat).map(|p| p.chips).unwrap_or(0));
                if bet > 0 {
                    if let Some(v) = self.state.player_mut(villain_seat) {
                        v.chips -= bet;
                        v.current_street_bet = bet;
                        v.total_hand_contribution += bet;
                        v.is_all_in = v.chips == 0;
                        v.last_action = Some(ActionDisplay {
                            kind: if v.is_all_in {
                                ActionDisplayKind::AllIn
                            } else {
                                ActionDisplayKind::Bet
                            },
                            text: format!("BET ${bet}"),
                        });
                        let vname = v.name.clone();
                        let vpos = v.position;
                        self.state.current_street_bet = bet;
                        self.state.last_full_raise_size = bet.max(self.state.big_blind);
                        self.state.acted_since_last_full_raise.insert(villain_seat);
                        self.state.street_first_aggressor_seat = Some(villain_seat);
                        self.state.action_log.push(ActionEvent {
                            id: Uuid::new_v4(),
                            street: self.state.street,
                            seat_index: villain_seat,
                            player_name: vname,
                            position: vpos,
                            is_hero: false,
                            action: PlayerAction::Bet(bet),
                            amount_added: bet,
                            pot_after: self.state.total_pot(),
                            display_text: format!("Bet ${bet}"),
                        });
                    }
                }
            }
        }

        self.range_model.reset_for_players(&self.state.players);
        self.state.current_actor_seat_index = Some(hero_idx);
        true
    }

    fn post_blind(&mut self, seat: usize, blind: i64, is_sb: bool) -> i64 {
        let Some(p) = self.state.player_mut(seat) else {
            return 0;
        };
        let actual = blind.min(p.chips);
        p.chips -= actual;
        p.current_street_bet += actual;
        p.total_hand_contribution += actual;
        if p.chips == 0 {
            p.is_all_in = true;
        }
        let kind = if is_sb {
            ActionDisplayKind::SmallBlind
        } else {
            ActionDisplayKind::BigBlind
        };
        let label = if is_sb {
            format!("SB ${actual}")
        } else {
            format!("BB ${actual}")
        };
        p.last_action = Some(ActionDisplay { kind, text: label });
        let pname = p.name.clone();
        let pos = p.position;
        let is_hero = p.is_hero;
        let pot_after = self.state.total_pot();
        self.state.action_log.push(ActionEvent {
            id: Uuid::new_v4(),
            street: Street::Preflop,
            seat_index: seat,
            player_name: pname,
            position: pos,
            is_hero,
            action: PlayerAction::Bet(actual),
            amount_added: actual,
            pot_after,
            display_text: if is_sb {
                format!("Đặt SB ${actual}")
            } else {
                format!("Đặt BB ${actual}")
            },
        });
        actual
    }

    pub fn legal_actions(&self, seat_index: usize) -> Option<LegalActions> {
        if self.state.is_hand_finished || self.state.current_actor_seat_index != Some(seat_index) {
            return None;
        }
        self.projected_legal_actions(seat_index)
    }

    pub fn projected_legal_actions(&self, seat_index: usize) -> Option<LegalActions> {
        let player = self.state.player(seat_index)?;
        if !player.can_act_in_betting_round() {
            return None;
        }
        let to_call = (self.state.current_street_bet - player.current_street_bet).max(0);
        let actual_call = to_call.min(player.chips);
        let max_total = player.current_street_bet + player.chips;
        let has_acted = self.state.acted_since_last_full_raise.contains(&seat_index);
        let can_reopen = !has_acted || to_call >= self.state.last_full_raise_size;

        if self.state.current_street_bet == 0 {
            Some(LegalActions {
                can_fold: false,
                can_check: true,
                call_amount: 0,
                can_bet: player.chips > 0,
                can_raise: false,
                min_bet_or_raise_to: self.state.big_blind.min(max_total),
                max_bet_or_raise_to: max_total,
                can_reopen_betting: true,
            })
        } else {
            let min_full_raise =
                self.state.current_street_bet + self.state.big_blind.max(self.state.last_full_raise_size);
            let has_chips_to_raise = max_total > self.state.current_street_bet;
            let can_raise = can_reopen && has_chips_to_raise;
            Some(LegalActions {
                can_fold: to_call > 0,
                can_check: to_call == 0,
                call_amount: actual_call,
                can_bet: false,
                can_raise,
                min_bet_or_raise_to: min_full_raise.min(max_total),
                max_bet_or_raise_to: max_total,
                can_reopen_betting: can_reopen,
            })
        }
    }

    pub fn sanitize_action(&self, raw: PlayerAction, legal: &LegalActions) -> PlayerAction {
        match raw {
            PlayerAction::Fold => {
                if legal.can_fold {
                    PlayerAction::Fold
                } else if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
            PlayerAction::Check => {
                if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
            PlayerAction::Call => {
                if legal.can_check && legal.call_amount == 0 {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
            PlayerAction::Bet(amt) => {
                if legal.can_bet {
                    PlayerAction::Bet(amt.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to))
                } else if legal.can_raise {
                    PlayerAction::Raise(amt.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to))
                } else if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
            PlayerAction::Raise(total) => {
                if legal.can_raise {
                    PlayerAction::Raise(
                        total.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to),
                    )
                } else if legal.can_bet {
                    PlayerAction::Bet(
                        total.clamp(legal.min_bet_or_raise_to, legal.max_bet_or_raise_to),
                    )
                } else if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
            PlayerAction::AllIn => {
                if legal.max_bet_or_raise_to > self.state.current_street_bet {
                    if legal.can_bet {
                        PlayerAction::Bet(legal.max_bet_or_raise_to)
                    } else if legal.can_raise {
                        PlayerAction::Raise(legal.max_bet_or_raise_to)
                    } else if legal.can_check {
                        PlayerAction::Check
                    } else {
                        PlayerAction::Call
                    }
                } else if legal.can_check {
                    PlayerAction::Check
                } else {
                    PlayerAction::Call
                }
            }
        }
    }

    pub fn apply_action(&mut self, seat_index: usize, raw: PlayerAction) -> Option<(ActionEvent, HandTransition)> {
        let legal = self.legal_actions(seat_index)?;
        let action = self.sanitize_action(raw, &legal);
        let prev_street_bet = self.state.current_street_bet;
        let preflop_raises_before = self.state.preflop_raise_count;
        let street = self.state.street;

        // Track 3-bet / cbet / fold-to-cbet opportunities before mutation
        let is_preflop_aggressor = self.state.preflop_aggressor_seat == Some(seat_index);
        let cbet_occurred = self.state.cbet_occurred_this_hand;
        if street == Street::Preflop && preflop_raises_before == 1 {
            if let Some(p) = self.state.player_mut(seat_index) {
                p.hud.three_bet_opps += 1;
            }
        }
        if street == Street::Flop && is_preflop_aggressor && prev_street_bet == 0 {
            if let Some(p) = self.state.player_mut(seat_index) {
                p.hud.cbet_opps += 1;
            }
        }
        if street == Street::Flop && self.state.cbet_occurred_this_hand && !is_preflop_aggressor {
            if let Some(p) = self.state.player_mut(seat_index) {
                p.hud.fold_to_cbet_opps += 1;
            }
        }

        let mut amount_added = 0i64;
        let display_kind;
        let display_text;

        match action {
            PlayerAction::Fold => {
                if let Some(p) = self.state.player_mut(seat_index) {
                    p.is_folded = true;
                    if street == Street::Flop && cbet_occurred && !is_preflop_aggressor {
                        p.hud.fold_to_cbet_count += 1;
                    }
                }
                display_kind = ActionDisplayKind::Fold;
                display_text = "Fold".to_string();
            }
            PlayerAction::Check => {
                self.state.acted_since_last_full_raise.insert(seat_index);
                display_kind = ActionDisplayKind::Check;
                display_text = "Check".to_string();
            }
            PlayerAction::Call => {
                let mut went_all_in = false;
                if let Some(p) = self.state.player_mut(seat_index) {
                    let add = legal.call_amount.min(p.chips);
                    p.chips -= add;
                    p.current_street_bet += add;
                    p.total_hand_contribution += add;
                    amount_added = add;
                    if p.chips == 0 {
                        p.is_all_in = true;
                        went_all_in = true;
                    }
                    if street == Street::Preflop && !p.hand_vpip_recorded {
                        p.hud.vpip_hands += 1;
                        p.hand_vpip_recorded = true;
                    } else if street > Street::Preflop {
                        p.hud.calls += 1;
                    }
                }
                self.state.acted_since_last_full_raise.insert(seat_index);
                display_kind = if went_all_in {
                    ActionDisplayKind::AllIn
                } else {
                    ActionDisplayKind::Call
                };
                display_text = if went_all_in {
                    format!("All-in ${amount_added}")
                } else {
                    format!("Call ${amount_added}")
                };
            }
            PlayerAction::Bet(target) => {
                let mut went_all_in = false;
                let mut mark_cbet = false;
                if let Some(p) = self.state.player_mut(seat_index) {
                    let add = (target - p.current_street_bet).clamp(0, p.chips);
                    p.chips -= add;
                    p.current_street_bet += add;
                    p.total_hand_contribution += add;
                    amount_added = add;
                    if p.chips == 0 {
                        p.is_all_in = true;
                        went_all_in = true;
                    }
                    if street == Street::Flop && is_preflop_aggressor && prev_street_bet == 0 {
                        p.hud.cbet_count += 1;
                        mark_cbet = true;
                    }
                    if street > Street::Preflop {
                        p.hud.bets_and_raises += 1;
                    }
                }
                if mark_cbet {
                    self.state.cbet_occurred_this_hand = true;
                }
                let new_bet = self.state.player(seat_index).map(|p| p.current_street_bet).unwrap_or(target);
                self.state.current_street_bet = new_bet;
                self.state.last_full_raise_size = self.state.big_blind.max(new_bet);
                self.state.acted_since_last_full_raise.clear();
                self.state.acted_since_last_full_raise.insert(seat_index);
                if self.state.street_first_aggressor_seat.is_none() {
                    self.state.street_first_aggressor_seat = Some(seat_index);
                }
                display_kind = if went_all_in {
                    ActionDisplayKind::AllIn
                } else {
                    ActionDisplayKind::Bet
                };
                display_text = if went_all_in {
                    format!("All-in ${new_bet}")
                } else {
                    format!("Bet ${new_bet}")
                };
            }
            PlayerAction::Raise(target) => {
                let mut went_all_in = false;
                let mut new_total = target;
                if let Some(p) = self.state.player_mut(seat_index) {
                    let add = (target - p.current_street_bet).clamp(0, p.chips);
                    p.chips -= add;
                    p.current_street_bet += add;
                    p.total_hand_contribution += add;
                    amount_added = add;
                    new_total = p.current_street_bet;
                    if p.chips == 0 {
                        p.is_all_in = true;
                        went_all_in = true;
                    }
                    if street == Street::Preflop {
                        if !p.hand_vpip_recorded {
                            p.hud.vpip_hands += 1;
                            p.hand_vpip_recorded = true;
                        }
                        if !p.hand_pfr_recorded {
                            p.hud.pfr_hands += 1;
                            p.hand_pfr_recorded = true;
                        }
                    } else {
                        p.hud.bets_and_raises += 1;
                    }
                }
                let raise_increment = new_total - prev_street_bet;
                let is_full_raise = raise_increment >= self.state.last_full_raise_size;
                self.state.current_street_bet = self.state.current_street_bet.max(new_total);
                if is_full_raise {
                    self.state.last_full_raise_size = raise_increment;
                    self.state.acted_since_last_full_raise.clear();
                    self.state.acted_since_last_full_raise.insert(seat_index);
                } else {
                    // Short all-in: do NOT clear acted_since_last_full_raise or shrink last_full_raise_size
                    self.state.acted_since_last_full_raise.insert(seat_index);
                }
                if street == Street::Preflop {
                    self.state.preflop_raise_count += 1;
                    self.state.preflop_aggressor_seat = Some(seat_index);
                    if self.state.preflop_raise_count == 2 {
                        if let Some(p) = self.state.player_mut(seat_index) {
                            p.hud.three_bet_count += 1;
                        }
                    }
                }
                if self.state.street_first_aggressor_seat.is_none() {
                    self.state.street_first_aggressor_seat = Some(seat_index);
                }
                display_kind = if went_all_in {
                    ActionDisplayKind::AllIn
                } else {
                    ActionDisplayKind::Raise
                };
                display_text = if went_all_in {
                    format!("All-in ${new_total}")
                } else {
                    format!("Raise ${new_total}")
                };
            }
            PlayerAction::AllIn => unreachable!("sanitized to Bet/Raise/Call/Check"),
        }

        if let Some(p) = self.state.player_mut(seat_index) {
            p.last_action = Some(ActionDisplay {
                kind: display_kind,
                text: display_text.clone(),
            });
        }

        // Narrow opponent range model
        if let Some(p_snap) = self.state.player(seat_index).cloned() {
            self.range_model.update_after_action(
                &p_snap,
                action,
                street,
                &self.state.community_cards,
                preflop_raises_before,
            );
        }

        self.state.action_seq += 1;
        let pot_after = self.state.total_pot();
        let p_ref = self.state.player(seat_index)?;
        let event = ActionEvent {
            id: Uuid::new_v4(),
            street,
            seat_index,
            player_name: p_ref.name.clone(),
            position: p_ref.position,
            is_hero: p_ref.is_hero,
            action,
            amount_added,
            pot_after,
            display_text,
        };
        self.state.action_log.push(event.clone());

        // Check immediate fold win
        let survivors: Vec<usize> = self
            .state
            .active_non_folded_players()
            .into_iter()
            .map(|p| p.seat_index)
            .collect();
        if survivors.len() == 1 {
            self.collect_street_bets_into_pot();
            let winner_seat = survivors[0];
            let pot_won = self.state.committed_pot;
            self.state.committed_pot = 0;
            let mut winner_name = String::new();
            if let Some(w) = self.state.player_mut(winner_seat) {
                w.chips += pot_won;
                w.hud.hands_won += 1;
                w.revealed_at_showdown = false;
                winner_name = w.name.clone();
            }
            self.state.winners = vec![WinnerPayout {
                seat_index: winner_seat,
                player_name: winner_name.clone(),
                amount_won_chips: pot_won,
                hand_description: "Tất cả đối thủ đã Fold".into(),
                best_five_card_ids: vec![],
            }];
            self.state.hand_summary_insight = format!(
                "{winner_name} thắng pot {} (đối thủ bỏ bài).",
                PokerCurrency::format_chips(pot_won, false)
            );
            self.finalize_hand_reveal();
            return Some((event, HandTransition::HandFinished));
        }

        // Check betting round complete
        if self.is_betting_round_complete() {
            let trans = self.advance_street_or_finish();
            return Some((event, trans));
        }

        // Next actionable seat clockwise
        let next = self.next_actionable_seat_after(seat_index);
        if let Some(ns) = next {
            self.state.current_actor_seat_index = Some(ns);
            Some((event, HandTransition::NextActor(ns)))
        } else {
            let trans = self.advance_street_or_finish();
            Some((event, trans))
        }
    }

    fn is_betting_round_complete(&self) -> bool {
        let actionable = self.state.players_able_to_act();
        if actionable.is_empty() {
            return true;
        }
        actionable.iter().all(|p| {
            p.current_street_bet == self.state.current_street_bet
                && self.state.acted_since_last_full_raise.contains(&p.seat_index)
        })
    }

    fn collect_street_bets_into_pot(&mut self) {
        let sum: i64 = self.state.players.iter().map(|p| p.current_street_bet).sum();
        self.state.committed_pot += sum;
        for p in &mut self.state.players {
            p.current_street_bet = 0;
            if !p.is_folded && !p.is_all_in {
                p.last_action = None;
            }
        }
        self.state.current_street_bet = 0;
        self.state.last_full_raise_size = self.state.big_blind;
        self.state.acted_since_last_full_raise.clear();
        self.state.street_first_aggressor_seat = None;
    }

    fn advance_street_or_finish(&mut self) -> HandTransition {
        self.collect_street_bets_into_pot();

        if self.state.players_able_to_act().len() <= 1 {
            if self.state.street == Street::River {
                self.finish_at_showdown();
                return HandTransition::HandFinished;
            }
            self.state.current_actor_seat_index = None;
            self.state.is_runout_pending = true;
            return HandTransition::RunoutRequired;
        }

        match self.state.street {
            Street::Preflop => {
                self.state.street = Street::Flop;
                let cards = self.deck.draw_n(3);
                self.state.community_cards.extend(cards);
                for p in &mut self.state.players {
                    if p.is_active_in_hand() {
                        p.hud.saw_flop += 1;
                    }
                }
                self.state.current_actor_seat_index = self.find_first_postflop_actor();
                HandTransition::StreetAdvanced(Street::Flop)
            }
            Street::Flop => {
                self.state.street = Street::Turn;
                let cards = self.deck.draw_n(1);
                self.state.community_cards.extend(cards);
                self.state.current_actor_seat_index = self.find_first_postflop_actor();
                HandTransition::StreetAdvanced(Street::Turn)
            }
            Street::Turn => {
                self.state.street = Street::River;
                let cards = self.deck.draw_n(1);
                self.state.community_cards.extend(cards);
                self.state.current_actor_seat_index = self.find_first_postflop_actor();
                HandTransition::StreetAdvanced(Street::River)
            }
            Street::River => {
                self.finish_at_showdown();
                HandTransition::HandFinished
            }
        }
    }

    pub fn step_runout_street(&mut self) -> HandTransition {
        if self.state.is_hand_finished {
            return HandTransition::HandFinished;
        }
        match self.state.street {
            Street::Preflop => {
                self.state.street = Street::Flop;
                let cards = self.deck.draw_n(3);
                self.state.community_cards.extend(cards);
                for p in &mut self.state.players {
                    if p.is_active_in_hand() {
                        p.hud.saw_flop += 1;
                    }
                }
                HandTransition::StreetAdvanced(Street::Flop)
            }
            Street::Flop => {
                self.state.street = Street::Turn;
                let cards = self.deck.draw_n(1);
                self.state.community_cards.extend(cards);
                HandTransition::StreetAdvanced(Street::Turn)
            }
            Street::Turn => {
                self.state.street = Street::River;
                let cards = self.deck.draw_n(1);
                self.state.community_cards.extend(cards);
                self.finish_at_showdown();
                HandTransition::HandFinished
            }
            Street::River => {
                self.finish_at_showdown();
                HandTransition::HandFinished
            }
        }
    }

    fn finish_at_showdown(&mut self) {
        while self.state.community_cards.len() < 5 {
            if let Some(c) = self.deck.draw() {
                self.state.community_cards.push(c);
            } else {
                break;
            }
        }
        let pots = self.state.current_pots();
        let mut scores: HashMap<usize, u32> = HashMap::new();
        let mut descs: HashMap<usize, (String, Vec<u8>)> = HashMap::new();

        for p in &mut self.state.players {
            if p.is_active_in_hand() && p.hole_cards.len() == 2 {
                p.revealed_at_showdown = true;
                p.hud.went_to_showdown += 1;
                let mut all = p.hole_cards.clone();
                all.extend_from_slice(&self.state.community_cards);
                let win_eval = HandEvaluator::evaluate_with_winning_cards(&all);
                scores.insert(p.seat_index, win_eval.hand.score);
                descs.insert(
                    p.seat_index,
                    (win_eval.hand.description, win_eval.best_five_card_ids),
                );
            }
        }

        let all_seats: Vec<usize> = self.state.players.iter().map(|p| p.seat_index).collect();
        let ordered_from_btn = Self::seats_clockwise_from(self.state.button_seat_index, &all_seats);
        let mut left_of_button: Vec<usize> = ordered_from_btn.iter().skip(1).copied().collect();
        if let Some(&btn) = ordered_from_btn.first() {
            left_of_button.push(btn);
        }

        let awards = PotManager::resolve_showdown(&pots, &scores, &left_of_button);
        let mut totals_by_seat: HashMap<usize, i64> = HashMap::new();
        for a in &awards {
            *totals_by_seat.entry(a.seat_index).or_insert(0) += a.amount;
        }

        let mut winners = Vec::new();
        for (seat, won) in &totals_by_seat {
            if let Some(p) = self.state.player_mut(*seat) {
                p.chips += *won;
                p.hud.hands_won += 1;
                p.hud.won_at_showdown += 1;
                let (desc, best5) = descs
                    .get(seat)
                    .cloned()
                    .unwrap_or_else(|| ("Showdown".into(), vec![]));
                winners.push(WinnerPayout {
                    seat_index: *seat,
                    player_name: p.name.clone(),
                    amount_won_chips: *won,
                    hand_description: desc,
                    best_five_card_ids: best5,
                });
            }
        }
        winners.sort_by(|a, b| b.amount_won_chips.cmp(&a.amount_won_chips));
        self.state.committed_pot = 0;

        if let Some(top) = winners.first() {
            self.state.hand_summary_insight = format!(
                "{} thắng {} với {}",
                top.player_name,
                PokerCurrency::format_chips(top.amount_won_chips, false),
                top.hand_description
            );
        }
        self.state.winners = winners;
        self.finalize_hand_reveal();
    }

    fn finalize_hand_reveal(&mut self) {
        self.state.is_hand_finished = true;
        self.state.is_runout_pending = false;
        self.state.current_actor_seat_index = None;
        let deck_csv = self.deck.initial_order_notations().join(",");
        self.state.deck_reveal = Some(DeckReveal {
            hand_number: self.state.hand_number,
            server_salt: self.server_salt.clone(),
            deck_order_csv: deck_csv,
            commitment_sha256: self.state.deck_commitment.clone(),
        });
    }

    pub fn revealed_hands_summary(&self) -> Vec<RevealedHand> {
        let mut out = Vec::new();
        for p in &self.state.players {
            if p.revealed_at_showdown && p.hole_cards.len() == 2 {
                let mut all = p.hole_cards.clone();
                all.extend_from_slice(&self.state.community_cards);
                let eval = HandEvaluator::evaluate(&all);
                out.push(RevealedHand {
                    seat_index: p.seat_index,
                    player_name: p.name.clone(),
                    position: p.position,
                    hole_cards: p.hole_cards.clone(),
                    hand_description: eval.description,
                });
            }
        }
        out
    }

    fn next_seat_after(seat: usize, sorted_seats: &[usize]) -> usize {
        for &s in sorted_seats {
            if s > seat {
                return s;
            }
        }
        sorted_seats[0]
    }

    fn seats_clockwise_from(start: usize, sorted_seats: &[usize]) -> Vec<usize> {
        if let Some(pos) = sorted_seats.iter().position(|&s| s == start) {
            let mut out = Vec::with_capacity(sorted_seats.len());
            out.extend_from_slice(&sorted_seats[pos..]);
            out.extend_from_slice(&sorted_seats[..pos]);
            out
        } else {
            sorted_seats.to_vec()
        }
    }

    fn first_actionable_seat(&self, starting_from: usize) -> Option<usize> {
        let all: Vec<usize> = self.state.players.iter().map(|p| p.seat_index).collect();
        let ordered = Self::seats_clockwise_from(starting_from, &all);
        for seat in ordered {
            if let Some(p) = self.state.player(seat) {
                if p.can_act_in_betting_round() {
                    return Some(seat);
                }
            }
        }
        None
    }

    fn next_actionable_seat_after(&self, current_seat: usize) -> Option<usize> {
        let all: Vec<usize> = self.state.players.iter().map(|p| p.seat_index).collect();
        let ordered = Self::seats_clockwise_from(current_seat, &all);
        for seat in ordered.into_iter().skip(1) {
            if let Some(p) = self.state.player(seat) {
                if p.can_act_in_betting_round() {
                    return Some(seat);
                }
            }
        }
        None
    }

    fn find_first_postflop_actor(&self) -> Option<usize> {
        let all: Vec<usize> = self.state.players.iter().map(|p| p.seat_index).collect();
        let ordered = Self::seats_clockwise_from(self.state.button_seat_index, &all);
        for seat in ordered.iter().skip(1) {
            if let Some(p) = self.state.player(*seat) {
                if p.can_act_in_betting_round() {
                    return Some(*seat);
                }
            }
        }
        if let Some(&btn) = ordered.first() {
            if let Some(p) = self.state.player(btn) {
                if p.can_act_in_betting_round() {
                    return Some(btn);
                }
            }
        }
        None
    }
}
