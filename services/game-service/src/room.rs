use chrono::{DateTime, Utc};
use poker_core::{
    AICoach, ActionDisplayKind, BotAI, BotAggressionLevel, BotDecision, BotSpeed, BotThinkingMode,
    CoachAdvice, CustomTrainingScenario, DecisionGrade, DrillMode, GameState, HandRecord,
    HandTransition, LegalActions, PlayerAction, PokerCurrency, PokerEngine, Position, TableSize,
};
use serde::{Deserialize, Serialize};
use service_common::{constant_time_eq_str, hash_pin, sanitize_chat_text};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomSummary {
    pub code: String,
    pub name: String,
    pub host_name: String,
    pub table_size: TableSize,
    pub human_count: usize,
    pub bot_count: usize,
    pub spectator_count: usize,
    pub is_private: bool,
    pub auto_fill_bots: bool,
    pub drill_mode: DrillMode,
    pub bot_thinking_mode: BotThinkingMode,
    pub bot_aggression: BotAggressionLevel,
    pub hand_number: u64,
    pub stakes_label: String,
    pub is_solo_practice: bool,
    pub ai_support_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableChatEntry {
    pub id: Uuid,
    pub sender_name: String,
    pub seat_index: Option<usize>,
    pub text: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionSpotlight {
    pub seat_index: usize,
    pub player_name: String,
    pub position: Position,
    pub kind: ActionDisplayKind,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ChipFlightRoute {
    SeatToBetSpot { seat_index: usize },
    BetSpotToPot { seat_index: usize },
    PotToWinner { seat_index: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipFlightCue {
    pub id: Uuid,
    pub route: ChipFlightRoute,
    pub amount: i64,
    pub is_aggressive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomSettingsPayload {
    pub table_size: Option<TableSize>,
    pub drill_mode: Option<DrillMode>,
    pub bot_speed: Option<BotSpeed>,
    pub bot_aggression: Option<BotAggressionLevel>,
    pub bot_thinking_mode: Option<BotThinkingMode>,
    pub auto_fill_bots: Option<bool>,
    pub auto_deal_next_hand: Option<bool>,
    pub auto_rebuy_bots: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClientWsMessage {
    Action { action: PlayerAction },
    NextHand,
    Rebuy { #[serde(default)] top_up_only: bool },
    FastForward,
    Chat { text: String },
    SitDown { seat_index: Option<usize> },
    StandUp,
    UpdateSettings { settings: RoomSettingsPayload },
    LaunchScenario { scenario: CustomTrainingScenario },
    Ping,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ServerWsMessage {
    Joined {
        room: RoomSummary,
        seat_index: Option<usize>,
        user_id: String,
        chat: Vec<TableChatEntry>,
    },
    Error {
        message: String,
    },
    StateUpdate {
        room: RoomSummary,
        state: GameState,
        viewer_seat_index: Option<usize>,
        legal_actions: Option<LegalActions>,
        projected_legal_actions: Option<LegalActions>,
        current_raiser_seat: Option<usize>,
        action_spotlight: Option<ActionSpotlight>,
        chip_cues: Vec<ChipFlightCue>,
        bot_drama_by_seat: HashMap<usize, String>,
        thinking_ai_seat: Option<usize>,
        turn_deadline_ms: Option<i64>,
        turn_total_ms: Option<i64>,
        auto_next_hand_ms: Option<i64>,
        live_advice: Option<CoachAdvice>,
        is_preview_advice: bool,
        active_scenario: Option<CustomTrainingScenario>,
        pending_join_next_hand: bool,
        is_fast_forwarding: bool,
    },
    DecisionGraded {
        grade: DecisionGrade,
    },
    ChatBroadcast {
        entry: TableChatEntry,
    },
    HandCompleted {
        record: HandRecord,
    },
    Pong,
}

pub enum RoomCommand {
    GetSummary {
        reply: oneshot::Sender<RoomSummary>,
    },
    Connect {
        conn_id: Uuid,
        user_id: String,
        display_name: String,
        pin: Option<String>,
        prefer_spectate: bool,
        tx: mpsc::UnboundedSender<ServerWsMessage>,
    },
    Disconnect {
        conn_id: Uuid,
    },
    ClientMsg {
        conn_id: Uuid,
        msg: ClientWsMessage,
    },
}

struct PeerConn {
    conn_id: Uuid,
    user_id: String,
    display_name: String,
    tx: mpsc::UnboundedSender<ServerWsMessage>,
    last_chat_at: Option<Instant>,
    last_action_at: Option<Instant>,
}

struct RoomActor {
    code: String,
    name: String,
    host_user_id: Option<String>,
    host_name: String,
    pin_hash: Option<String>,
    is_solo_practice: bool,
    ai_support_enabled: bool,
    auto_fill_bots: bool,
    auto_rebuy_bots: bool,
    auto_deal_next_hand: bool,
    drill_mode: DrillMode,
    bot_speed: BotSpeed,
    bot_aggression: BotAggressionLevel,
    bot_thinking_mode: BotThinkingMode,
    engine: PokerEngine,
    peers: HashMap<Uuid, PeerConn>,
    /// user_id -> assigned seat_index
    seat_by_user: HashMap<String, usize>,
    /// user_id -> display_name waiting for next hand to take an open bot seat
    queued_humans: Vec<(String, String)>,
    /// disconnected users with grace expiry
    disconnected_since: HashMap<String, Instant>,
    chat_log: Vec<TableChatEntry>,
    current_raiser_seat: Option<usize>,
    action_spotlight: Option<ActionSpotlight>,
    bot_drama_by_seat: HashMap<usize, String>,
    thinking_ai_seat: Option<usize>,
    turn_deadline: Option<(Instant, u64)>,
    auto_deal_deadline: Option<Instant>,
    is_fast_forwarding: bool,
    active_scenario: Option<CustomTrainingScenario>,
    /// per-hand recorded grades for each seated human user_id
    hand_grades_by_user: HashMap<String, Vec<DecisionGrade>>,
    /// stack at start of current hand per seat (for accurate hero_net_chips)
    hand_start_stacks: HashMap<usize, i64>,
    /// cached advice per user_id for grading their next decision
    last_advice_by_user: HashMap<String, CoachAdvice>,
    http: reqwest::Client,
    ai_service_url: String,
    auth_service_url: String,
    internal_secret: String,
}

pub struct RoomConfigInit {
    pub code: String,
    pub name: String,
    pub host_user_id: Option<String>,
    pub host_name: String,
    pub pin: Option<String>,
    pub is_solo_practice: bool,
    pub table_size: TableSize,
    pub auto_fill_bots: bool,
    pub drill_mode: DrillMode,
    pub bot_thinking_mode: BotThinkingMode,
    pub bot_aggression: BotAggressionLevel,
    pub bot_speed: BotSpeed,
    pub auto_deal_next_hand: bool,
}

pub fn spawn_room_actor(
    cfg: RoomConfigInit,
    http: reqwest::Client,
    ai_service_url: String,
    auth_service_url: String,
    internal_secret: String,
) -> mpsc::UnboundedSender<RoomCommand> {
    let (tx, rx) = mpsc::unbounded_channel();
    let pin_hash = cfg
        .pin
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| hash_pin(p, &cfg.code));

    let mut engine = PokerEngine::new(cfg.table_size, "Tuấn Shark", None);
    // Start with all seats as bots until humans join (auto-fill bots!)
    for seat in 0..cfg.table_size.count() {
        engine.configure_seat_as_bot(seat);
        if !cfg.auto_fill_bots {
            if let Some(p) = engine.state.player_mut(seat) {
                p.is_sitting_out = true;
            }
        }
    }

    let actor = RoomActor {
        code: cfg.code,
        name: cfg.name,
        host_user_id: cfg.host_user_id,
        host_name: cfg.host_name,
        pin_hash,
        is_solo_practice: cfg.is_solo_practice,
        ai_support_enabled: cfg.is_solo_practice,
        auto_fill_bots: cfg.auto_fill_bots,
        auto_rebuy_bots: true,
        auto_deal_next_hand: cfg.auto_deal_next_hand,
        drill_mode: cfg.drill_mode,
        bot_speed: cfg.bot_speed,
        bot_aggression: cfg.bot_aggression,
        bot_thinking_mode: cfg.bot_thinking_mode,
        engine,
        peers: HashMap::new(),
        seat_by_user: HashMap::new(),
        queued_humans: Vec::new(),
        disconnected_since: HashMap::new(),
        chat_log: Vec::new(),
        current_raiser_seat: None,
        action_spotlight: None,
        bot_drama_by_seat: HashMap::new(),
        thinking_ai_seat: None,
        turn_deadline: None,
        auto_deal_deadline: None,
        is_fast_forwarding: false,
        active_scenario: None,
        hand_grades_by_user: HashMap::new(),
        hand_start_stacks: HashMap::new(),
        last_advice_by_user: HashMap::new(),
        http,
        ai_service_url,
        auth_service_url,
        internal_secret,
    };

    tokio::spawn(actor.run(rx));
    tx
}

impl RoomActor {
    fn summary(&self) -> RoomSummary {
        let human_count = self
            .engine
            .state
            .players
            .iter()
            .filter(|p| p.is_human && !p.is_sitting_out)
            .count();
        let bot_count = self
            .engine
            .state
            .players
            .iter()
            .filter(|p| !p.is_human && !p.is_sitting_out)
            .count();
        let seated_users: HashSet<&String> = self.seat_by_user.keys().collect();
        let spectator_count = self
            .peers
            .values()
            .filter(|p| !seated_users.contains(&p.user_id))
            .count();

        RoomSummary {
            code: self.code.clone(),
            name: self.name.clone(),
            host_name: self.host_name.clone(),
            table_size: self.engine.state.table_size,
            human_count,
            bot_count,
            spectator_count,
            is_private: self.pin_hash.is_some(),
            auto_fill_bots: self.auto_fill_bots,
            drill_mode: self.drill_mode,
            bot_thinking_mode: self.bot_thinking_mode,
            bot_aggression: self.bot_aggression,
            hand_number: self.engine.state.hand_number,
            stakes_label: "$5/$10 · 1 BI = $1,000 (20k)".into(),
            is_solo_practice: self.is_solo_practice,
            ai_support_enabled: self.ai_support_enabled,
        }
    }

    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<RoomCommand>) {
        let mut tick = tokio::time::interval(Duration::from_millis(200));
        loop {
            tokio::select! {
                Some(cmd) = rx.recv() => {
                    self.handle_command(cmd).await;
                }
                _ = tick.tick() => {
                    self.on_tick().await;
                }
                else => break,
            }
        }
    }

    async fn handle_command(&mut self, cmd: RoomCommand) {
        match cmd {
            RoomCommand::GetSummary { reply } => {
                let _ = reply.send(self.summary());
            }
            RoomCommand::Connect {
                conn_id,
                user_id,
                display_name,
                pin,
                prefer_spectate,
                tx,
            } => {
                if self.is_solo_practice {
                    if self.host_user_id.is_none() {
                        self.host_user_id = Some(user_id.clone());
                        self.host_name = display_name.clone();
                    } else if self.host_user_id.as_deref() != Some(user_id.as_str()) {
                        let _ = tx.send(ServerWsMessage::Error {
                            message: "Bàn Luyện Tập Solo (có AI Coach) chỉ dành riêng cho 1 người, không thể vào chung.".into(),
                        });
                        return;
                    }
                }
                if let Some(expected_hash) = &self.pin_hash {
                    let supplied = pin.unwrap_or_default();
                    let actual_hash = hash_pin(&supplied, &self.code);
                    if !constant_time_eq_str(&actual_hash, expected_hash) {
                        let _ = tx.send(ServerWsMessage::Error {
                            message: "Mã PIN phòng không đúng.".into(),
                        });
                        return;
                    }
                }

                self.disconnected_since.remove(&user_id);
                self.peers.insert(
                    conn_id,
                    PeerConn {
                        conn_id,
                        user_id: user_id.clone(),
                        display_name: display_name.clone(),
                        tx: tx.clone(),
                        last_chat_at: None,
                        last_action_at: None,
                    },
                );

                let mut assigned_seat = self.seat_by_user.get(&user_id).copied();
                if let Some(seat) = assigned_seat {
                    if let Some(p) = self.engine.state.player_mut(seat) {
                        p.is_connected = true;
                        p.name = display_name.clone();
                    }
                } else if !prefer_spectate {
                    assigned_seat = self.try_seat_human(&user_id, &display_name, None);
                }

                if self.host_user_id.is_none() {
                    self.host_user_id = Some(user_id.clone());
                    self.host_name = display_name.clone();
                }

                let _ = tx.send(ServerWsMessage::Joined {
                    room: self.summary(),
                    seat_index: assigned_seat,
                    user_id: user_id.clone(),
                    chat: self.chat_log.clone(),
                });

                // Auto-start first hand as soon as at least 1 human joins and 2+ players exist
                if self.engine.state.hand_number == 0 && self.can_start_hand() {
                    self.start_new_hand().await;
                } else {
                    self.broadcast_state(vec![]).await;
                }
            }
            RoomCommand::Disconnect { conn_id } => {
                if let Some(peer) = self.peers.remove(&conn_id) {
                    let still_connected = self.peers.values().any(|p| p.user_id == peer.user_id);
                    if !still_connected {
                        self.queued_humans.retain(|(uid, _)| uid != &peer.user_id);
                        if let Some(&seat) = self.seat_by_user.get(&peer.user_id) {
                            if let Some(p) = self.engine.state.player_mut(seat) {
                                p.is_connected = false;
                            }
                            self.disconnected_since
                                .insert(peer.user_id.clone(), Instant::now());
                            self.broadcast_state(vec![]).await;
                        }
                    }
                }
            }
            RoomCommand::ClientMsg { conn_id, msg } => {
                self.handle_client_msg(conn_id, msg).await;
            }
        }
    }

    fn try_seat_human(
        &mut self,
        user_id: &str,
        display_name: &str,
        preferred_seat: Option<usize>,
    ) -> Option<usize> {
        if let Some(&existing) = self.seat_by_user.get(user_id) {
            return Some(existing);
        }
        // Choose an open seat (not currently human-occupied)
        let candidate = if let Some(pref) = preferred_seat {
            self.engine
                .state
                .player(pref)
                .filter(|p| !p.is_human)
                .map(|p| p.seat_index)
        } else {
            self.engine
                .state
                .players
                .iter()
                .find(|p| !p.is_human && (self.engine.state.is_hand_finished || p.is_folded || p.is_sitting_out))
                .or_else(|| self.engine.state.players.iter().find(|p| !p.is_human))
                .map(|p| p.seat_index)
        };

        let seat = candidate?;
        let can_claim_now = self.engine.state.is_hand_finished
            || self.engine.state.hand_number == 0
            || self
                .engine
                .state
                .player(seat)
                .map(|p| p.is_folded || p.is_sitting_out)
                .unwrap_or(false);

        if can_claim_now {
            self.engine
                .configure_seat_as_human(seat, user_id.to_string(), display_name.to_string());
            if !self.engine.state.is_hand_finished && self.engine.state.hand_number > 0 {
                if let Some(p) = self.engine.state.player_mut(seat) {
                    p.is_folded = true;
                    p.hole_cards.clear();
                }
            }
            self.seat_by_user.insert(user_id.to_string(), seat);
            Some(seat)
        } else {
            if !self.queued_humans.iter().any(|(u, _)| u == user_id) {
                self.queued_humans
                    .push((user_id.to_string(), display_name.to_string()));
            }
            None
        }
    }

    fn seat_queued_humans(&mut self) {
        let queued = std::mem::take(&mut self.queued_humans);
        for (uid, name) in queued {
            if !self.peers.values().any(|p| p.user_id == uid) {
                continue;
            }
            if let Some(seat) = self
                .engine
                .state
                .players
                .iter()
                .find(|p| !p.is_human)
                .map(|p| p.seat_index)
            {
                self.engine.configure_seat_as_human(seat, uid.clone(), name);
                self.seat_by_user.insert(uid, seat);
            }
        }
    }

    fn ensure_bot_fill(&mut self) {
        for seat in 0..self.engine.state.players.len() {
            let is_human = self.engine.state.players[seat].is_human;
            if !is_human {
                if self.auto_fill_bots {
                    self.engine.state.players[seat].is_sitting_out = false;
                } else {
                    self.engine.state.players[seat].is_sitting_out = true;
                }
            }
        }
    }

    fn can_start_hand(&self) -> bool {
        let ready = self
            .engine
            .state
            .players
            .iter()
            .filter(|p| {
                if p.is_human {
                    p.chips > 0
                } else {
                    self.auto_fill_bots && (p.chips > 0 || self.auto_rebuy_bots)
                }
            })
            .count();
        ready >= 2
    }

    async fn handle_client_msg(&mut self, conn_id: Uuid, msg: ClientWsMessage) {
        let Some((user_id, display_name)) = self
            .peers
            .get(&conn_id)
            .map(|p| (p.user_id.clone(), p.display_name.clone()))
        else {
            return;
        };

        match msg {
            ClientWsMessage::Ping => {
                if let Some(peer) = self.peers.get(&conn_id) {
                    let _ = peer.tx.send(ServerWsMessage::Pong);
                }
            }
            ClientWsMessage::Chat { text } => {
                if let Some(peer) = self.peers.get_mut(&conn_id) {
                    if let Some(last) = peer.last_chat_at {
                        if last.elapsed() < Duration::from_millis(600) {
                            return;
                        }
                    }
                    peer.last_chat_at = Some(Instant::now());
                }
                let clean = sanitize_chat_text(&text);
                if clean.is_empty() {
                    return;
                }
                let entry = TableChatEntry {
                    id: Uuid::new_v4(),
                    sender_name: display_name,
                    seat_index: self.seat_by_user.get(&user_id).copied(),
                    text: clean,
                    timestamp: Utc::now(),
                };
                self.chat_log.push(entry.clone());
                if self.chat_log.len() > 60 {
                    self.chat_log.remove(0);
                }
                for peer in self.peers.values() {
                    let _ = peer.tx.send(ServerWsMessage::ChatBroadcast {
                        entry: entry.clone(),
                    });
                }
            }
            ClientWsMessage::Action { action } => {
                if let Some(peer) = self.peers.get_mut(&conn_id) {
                    if let Some(last) = peer.last_action_at {
                        if last.elapsed() < Duration::from_millis(120) {
                            return;
                        }
                    }
                    peer.last_action_at = Some(Instant::now());
                }
                let Some(&seat) = self.seat_by_user.get(&user_id) else {
                    return;
                };
                if self.engine.state.is_hand_finished
                    || self.engine.state.current_actor_seat_index != Some(seat)
                {
                    return;
                }
                // Grade decision against cached GTO advice ONLY in Solo Practice (disabled in Online Fair-Play)
                if self.ai_support_enabled {
                    let street_before = self.engine.state.street;
                    if let Some(advice) = self.last_advice_by_user.get(&user_id).cloned() {
                        let grade = AICoach::grade_decision(street_before, action, &advice);
                        self.hand_grades_by_user
                            .entry(user_id.clone())
                            .or_default()
                            .push(grade.clone());
                        for peer in self.peers.values().filter(|p| p.user_id == user_id) {
                            let _ = peer.tx.send(ServerWsMessage::DecisionGraded {
                                grade: grade.clone(),
                            });
                        }
                    }
                }
                self.execute_seat_action(seat, action, None).await;
            }
            ClientWsMessage::NextHand => {
                if self.engine.state.is_hand_finished && self.can_start_hand() {
                    self.start_new_hand().await;
                }
            }
            ClientWsMessage::Rebuy { top_up_only } => {
                if let Some(&seat) = self.seat_by_user.get(&user_id) {
                    let allowed = self.engine.state.is_hand_finished
                        || self
                            .engine
                            .state
                            .player(seat)
                            .map(|p| p.is_folded || p.is_sitting_out || p.chips < self.engine.state.big_blind)
                            .unwrap_or(false);
                    if allowed && self.engine.rebuy_seat(seat, top_up_only) {
                        self.broadcast_state(vec![]).await;
                    }
                }
            }
            ClientWsMessage::FastForward => {
                let all_humans_inactive = self
                    .engine
                    .state
                    .players
                    .iter()
                    .filter(|p| p.is_human)
                    .all(|p| p.is_folded || p.is_all_in || p.is_sitting_out);
                if !self.engine.state.is_hand_finished && all_humans_inactive {
                    self.is_fast_forwarding = true;
                    self.broadcast_state(vec![]).await;
                }
            }
            ClientWsMessage::SitDown { seat_index } => {
                if let Some(seat) = self.try_seat_human(&user_id, &display_name, seat_index) {
                    if let Some(peer) = self.peers.get(&conn_id) {
                        let _ = peer.tx.send(ServerWsMessage::Joined {
                            room: self.summary(),
                            seat_index: Some(seat),
                            user_id: user_id.clone(),
                            chat: self.chat_log.clone(),
                        });
                    }
                }
                if self.engine.state.is_hand_finished && self.can_start_hand() && self.engine.state.hand_number == 0 {
                    self.start_new_hand().await;
                } else {
                    self.broadcast_state(vec![]).await;
                }
            }
            ClientWsMessage::StandUp => {
                if let Some(seat) = self.seat_by_user.remove(&user_id) {
                    self.engine.configure_seat_as_bot(seat);
                    if !self.auto_fill_bots {
                        if let Some(p) = self.engine.state.player_mut(seat) {
                            p.is_sitting_out = true;
                        }
                    }
                    self.broadcast_state(vec![]).await;
                }
            }
            ClientWsMessage::UpdateSettings { settings } => {
                if !self.is_solo_practice
                    && self.seat_by_user.len() > 1
                    && self.host_user_id.is_some()
                    && self.host_user_id.as_deref() != Some(user_id.as_str())
                {
                    return;
                }
                let mut need_resize = None;
                if let Some(ts) = settings.table_size {
                    if ts != self.engine.state.table_size {
                        need_resize = Some(ts);
                    }
                }
                if let Some(dm) = settings.drill_mode {
                    self.drill_mode = dm;
                }
                if let Some(bs) = settings.bot_speed {
                    self.bot_speed = bs;
                }
                if let Some(ba) = settings.bot_aggression {
                    self.bot_aggression = ba;
                }
                if let Some(bt) = settings.bot_thinking_mode {
                    self.bot_thinking_mode = bt;
                }
                if let Some(af) = settings.auto_fill_bots {
                    self.auto_fill_bots = af;
                    self.ensure_bot_fill();
                }
                if let Some(ad) = settings.auto_deal_next_hand {
                    self.auto_deal_next_hand = ad;
                }
                if let Some(ar) = settings.auto_rebuy_bots {
                    self.auto_rebuy_bots = ar;
                }

                if let Some(new_size) = need_resize {
                    self.rebuild_table_size(new_size).await;
                } else {
                    self.broadcast_state(vec![]).await;
                }
            }
            ClientWsMessage::LaunchScenario { scenario } => {
                if !self.ai_support_enabled {
                    if let Some(peer) = self.peers.get(&conn_id) {
                        let _ = peer.tx.send(ServerWsMessage::Error {
                            message: "Chế độ Online Fair-Play không cho phép chèn thế bài luyện tập.".into(),
                        });
                    }
                    return;
                }
                if !scenario.is_valid_playable() {
                    if let Some(peer) = self.peers.get(&conn_id) {
                        let _ = peer.tx.send(ServerWsMessage::Error {
                            message: "Tình huống bài không hợp lệ (trùng lá bài).".into(),
                        });
                    }
                    return;
                }
                // Ensure caller is hero at seat 0 if solo/host
                let seat = self.seat_by_user.get(&user_id).copied().unwrap_or(0);
                for p in &mut self.engine.state.players {
                    p.is_hero = p.seat_index == seat;
                }
                if self.engine.start_custom_scenario(&scenario) {
                    self.active_scenario = Some(scenario);
                    self.current_raiser_seat = self.engine.state.street_first_aggressor_seat;
                    self.action_spotlight = None;
                    self.bot_drama_by_seat.clear();
                    self.is_fast_forwarding = false;
                    self.hand_grades_by_user.clear();
                    self.snapshot_hand_start_stacks();
                    self.reset_turn_timer();
                    self.broadcast_state(vec![]).await;
                }
            }
        }
    }

    async fn rebuild_table_size(&mut self, new_size: TableSize) {
        let existing_humans: Vec<(String, String)> = self
            .seat_by_user
            .iter()
            .filter_map(|(uid, &seat)| {
                self.engine
                    .state
                    .player(seat)
                    .map(|p| (uid.clone(), p.name.clone()))
            })
            .collect();
        self.engine = PokerEngine::new(new_size, "Tuấn Shark", None);
        self.seat_by_user.clear();
        for seat in 0..new_size.count() {
            self.engine.configure_seat_as_bot(seat);
        }
        for (i, (uid, name)) in existing_humans.into_iter().take(new_size.count()).enumerate() {
            self.engine.configure_seat_as_human(i, uid.clone(), name);
            self.seat_by_user.insert(uid, i);
        }
        self.ensure_bot_fill();
        if self.can_start_hand() {
            self.start_new_hand().await;
        } else {
            self.broadcast_state(vec![]).await;
        }
    }

    fn snapshot_hand_start_stacks(&mut self) {
        self.hand_start_stacks.clear();
        for p in &self.engine.state.players {
            self.hand_start_stacks
                .insert(p.seat_index, p.chips + p.total_hand_contribution);
        }
    }

    async fn start_new_hand(&mut self) {
        self.seat_queued_humans();
        self.ensure_bot_fill();
        self.active_scenario = None;
        self.current_raiser_seat = None;
        self.action_spotlight = None;
        self.bot_drama_by_seat.clear();
        self.thinking_ai_seat = None;
        self.is_fast_forwarding = false;
        self.auto_deal_deadline = None;
        self.hand_grades_by_user.clear();
        self.last_advice_by_user.clear();

        self.engine
            .start_new_hand(self.drill_mode, self.auto_rebuy_bots);
        self.snapshot_hand_start_stacks();
        self.reset_turn_timer();
        self.broadcast_state(vec![]).await;
    }

    fn reset_turn_timer(&mut self) {
        if self.engine.state.is_hand_finished || self.engine.state.is_runout_pending {
            self.turn_deadline = None;
            return;
        }
        let Some(actor_seat) = self.engine.state.current_actor_seat_index else {
            self.turn_deadline = None;
            return;
        };
        let is_human = self
            .engine
            .state
            .player(actor_seat)
            .map(|p| p.is_human)
            .unwrap_or(false);
        if is_human {
            let is_connected = self
                .engine
                .state
                .player(actor_seat)
                .map(|p| p.is_connected)
                .unwrap_or(false);
            let secs = if is_connected { 25 } else { 8 };
            self.turn_deadline = Some((Instant::now() + Duration::from_secs(secs), secs * 1000));
        } else {
            self.turn_deadline = None;
        }
    }

    async fn on_tick(&mut self) {
        // 1. Reclaim seats of long-disconnected humans (> 45s) back to bots
        let expired_users: Vec<String> = self
            .disconnected_since
            .iter()
            .filter(|(_, since)| since.elapsed() > Duration::from_secs(45))
            .map(|(u, _)| u.clone())
            .collect();
        for uid in expired_users {
            self.disconnected_since.remove(&uid);
            if let Some(seat) = self.seat_by_user.remove(&uid) {
                self.engine.configure_seat_as_bot(seat);
                if !self.auto_fill_bots {
                    if let Some(p) = self.engine.state.player_mut(seat) {
                        p.is_sitting_out = true;
                    }
                }
                self.broadcast_state(vec![]).await;
            }
        }

        // If nobody is watching/connected, stay idle to save CPU on 1 vCPU VPS!
        if self.peers.is_empty() {
            return;
        }

        // 2. Auto-deal next hand timer if armed
        if self.engine.state.is_hand_finished {
            if let Some(dl) = self.auto_deal_deadline {
                if Instant::now() >= dl && self.can_start_hand() {
                    self.start_new_hand().await;
                }
            }
            return;
        }

        // 3. Step runout streets smoothly on all-in
        if self.engine.state.is_runout_pending {
            let delay = if self.is_fast_forwarding {
                Duration::from_millis(150)
            } else {
                Duration::from_millis(620)
            };
            tokio::time::sleep(delay).await;
            let trans = self.engine.step_runout_street();
            let cues = if trans == HandTransition::HandFinished {
                self.build_winner_chip_cues()
            } else {
                vec![]
            };
            if trans == HandTransition::HandFinished {
                self.on_hand_finished().await;
            }
            self.broadcast_state(cues).await;
            return;
        }

        // 4. Check current actor: human timeout OR bot turn
        let Some(actor_seat) = self.engine.state.current_actor_seat_index else {
            return;
        };
        let is_human = self
            .engine
            .state
            .player(actor_seat)
            .map(|p| p.is_human)
            .unwrap_or(false);

        if is_human {
            if let Some((deadline, _)) = self.turn_deadline {
                if Instant::now() >= deadline {
                    if let Some(legal) = self.engine.legal_actions(actor_seat) {
                        let fallback = if legal.can_check {
                            PlayerAction::Check
                        } else {
                            PlayerAction::Fold
                        };
                        self.execute_seat_action(actor_seat, fallback, None).await;
                    }
                }
            }
            return;
        }

        // Bot actor turn -> request decision from ai-service (with local fallback)
        if let Some(legal) = self.engine.legal_actions(actor_seat) {
            if self.bot_thinking_mode != BotThinkingMode::FastHeuristic && !self.is_fast_forwarding
            {
                self.thinking_ai_seat = Some(actor_seat);
                self.broadcast_state(vec![]).await;
            }
            let decision = self.fetch_bot_decision(actor_seat, legal).await;
            let delay_ms = if self.is_fast_forwarding {
                30
            } else {
                decision.delay_ms
            };
            if delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
            self.thinking_ai_seat = None;
            // Re-verify seat is still current actor
            if !self.engine.state.is_hand_finished
                && self.engine.state.current_actor_seat_index == Some(actor_seat)
            {
                self.execute_seat_action(actor_seat, decision.action, decision.drama_note)
                    .await;
            }
        }
    }

    async fn fetch_bot_decision(&self, seat: usize, legal: LegalActions) -> BotDecision {
        let seed = (self.engine.state.hand_number << 16)
            ^ ((seat as u64) << 8)
            ^ self.engine.state.action_seq
            ^ 0xB07A_1337;
        let req_body = serde_json::json!({
            "state": self.engine.state,
            "seatIndex": seat,
            "legal": legal,
            "aggression": self.bot_aggression,
            "thinkingMode": self.bot_thinking_mode,
            "speed": self.bot_speed,
            "seed": seed,
        });
        let resp = self
            .http
            .post(format!("{}/internal/bot-decide", self.ai_service_url))
            .header("x-internal-secret", &self.internal_secret)
            .timeout(Duration::from_secs(3))
            .json(&req_body)
            .send()
            .await;

        if let Ok(r) = resp {
            if r.status().is_success() {
                if let Ok(dec) = r.json::<BotDecision>().await {
                    return dec;
                }
            }
        }
        // Zero-downtime fallback to local poker-core BotAI
        BotAI::decide(
            &self.engine.state,
            seat,
            &legal,
            &self.engine.range_model,
            self.bot_aggression,
            self.bot_thinking_mode,
            self.bot_speed,
            seed,
        )
    }

    async fn execute_seat_action(
        &mut self,
        seat: usize,
        raw_action: PlayerAction,
        drama_note: Option<String>,
    ) {
        let prev_street = self.engine.state.street;
        let pre_bet_seats: Vec<(usize, i64)> = self
            .engine
            .state
            .players
            .iter()
            .filter(|p| p.current_street_bet > 0)
            .map(|p| (p.seat_index, p.current_street_bet))
            .collect();

        let Some((evt, trans)) = self.engine.apply_action(seat, raw_action) else {
            return;
        };

        if let Some(note) = drama_note {
            self.bot_drama_by_seat.insert(seat, note);
        }

        let mut cues = Vec::new();
        let is_agg = matches!(
            evt.action,
            PlayerAction::Bet(_) | PlayerAction::Raise(_) | PlayerAction::AllIn
        );
        if evt.amount_added > 0 {
            cues.push(ChipFlightCue {
                id: Uuid::new_v4(),
                route: ChipFlightRoute::SeatToBetSpot { seat_index: seat },
                amount: evt.amount_added,
                is_aggressive: is_agg,
            });
        }

        if is_agg {
            self.current_raiser_seat = Some(seat);
            let kind = self
                .engine
                .state
                .player(seat)
                .and_then(|p| p.last_action.as_ref())
                .map(|a| a.kind)
                .unwrap_or(ActionDisplayKind::Raise);
            self.action_spotlight = Some(ActionSpotlight {
                seat_index: seat,
                player_name: evt.player_name.clone(),
                position: evt.position,
                kind,
                title: evt.display_text.clone(),
                subtitle: PokerCurrency::format_dual(evt.amount_added.max(self.engine.state.current_street_bet), false),
            });
        }

        if matches!(trans, HandTransition::StreetAdvanced(_) | HandTransition::RunoutRequired)
            && self.engine.state.street != prev_street
        {
            self.current_raiser_seat = None;
            self.action_spotlight = None;
            self.bot_drama_by_seat.clear();
            for (s, amt) in pre_bet_seats {
                cues.push(ChipFlightCue {
                    id: Uuid::new_v4(),
                    route: ChipFlightRoute::BetSpotToPot { seat_index: s },
                    amount: amt,
                    is_aggressive: false,
                });
            }
        }

        if trans == HandTransition::HandFinished {
            cues.extend(self.build_winner_chip_cues());
            self.on_hand_finished().await;
        } else {
            self.reset_turn_timer();
        }

        self.broadcast_state(cues).await;
    }

    fn build_winner_chip_cues(&self) -> Vec<ChipFlightCue> {
        self.engine
            .state
            .winners
            .iter()
            .map(|w| ChipFlightCue {
                id: Uuid::new_v4(),
                route: ChipFlightRoute::PotToWinner {
                    seat_index: w.seat_index,
                },
                amount: w.amount_won_chips,
                is_aggressive: true,
            })
            .collect()
    }

    async fn on_hand_finished(&mut self) {
        self.turn_deadline = None;
        self.is_fast_forwarding = false;
        let human_count = self.seat_by_user.len();
        if self.auto_deal_next_hand || human_count >= 2 {
            self.auto_deal_deadline = Some(Instant::now() + Duration::from_secs(6));
        }

        // Persist hand record to auth-service for each seated human & emit HandCompleted
        let revealed = self.engine.revealed_hands_summary();
        let total_pot: i64 = self.engine.state.winners.iter().map(|w| w.amount_won_chips).sum();
        let winner_seats: HashSet<usize> = self
            .engine
            .state
            .winners
            .iter()
            .map(|w| w.seat_index)
            .collect();

        let seated_pairs: Vec<(String, usize)> = self
            .seat_by_user
            .iter()
            .map(|(u, &s)| (u.clone(), s))
            .collect();

        for (user_id, seat_idx) in seated_pairs {
            let Some(hero) = self.engine.state.player(seat_idx) else {
                continue;
            };
            let start_stack = *self
                .hand_start_stacks
                .get(&seat_idx)
                .unwrap_or(&PokerCurrency::BUY_IN_CHIPS);
            let hero_net = hero.chips - start_stack;
            let hero_grades = self
                .hand_grades_by_user
                .get(&user_id)
                .cloned()
                .unwrap_or_default();

            let mut log_for_user = self.engine.state.action_log.clone();
            for e in &mut log_for_user {
                e.is_hero = e.seat_index == seat_idx;
            }

            let record = HandRecord {
                id: Uuid::new_v4(),
                hand_number: self.engine.state.hand_number,
                timestamp: Utc::now(),
                table_size: self.engine.state.table_size.count(),
                hero_position: hero.position,
                hero_cards: hero.hole_cards.clone(),
                community_cards: self.engine.state.community_cards.clone(),
                total_pot_chips: total_pot,
                hero_net_chips: hero_net,
                winners: self.engine.state.winners.clone(),
                revealed_hands: revealed.clone(),
                action_log: log_for_user,
                hero_grades,
                summary_insight: self.engine.state.hand_summary_insight.clone(),
                deck_reveal: self.engine.state.deck_reveal.clone(),
            };

            for peer in self.peers.values().filter(|p| p.user_id == user_id) {
                let _ = peer.tx.send(ServerWsMessage::HandCompleted {
                    record: record.clone(),
                });
            }

            // Build winrate deltas for all players at table
            let deltas: Vec<serde_json::Value> = self
                .engine
                .state
                .players
                .iter()
                .filter(|p| !p.is_sitting_out)
                .map(|p| {
                    let s0 = *self
                        .hand_start_stacks
                        .get(&p.seat_index)
                        .unwrap_or(&PokerCurrency::BUY_IN_CHIPS);
                    let tag = if p.seat_index == seat_idx {
                        "HERO"
                    } else if p.is_human {
                        "HUMAN"
                    } else {
                        p.archetype.map(|a| a.short_tag()).unwrap_or("BOT")
                    };
                    serde_json::json!({
                        "id": if p.seat_index == seat_idx { "hero".to_string() } else { p.name.clone() },
                        "name": p.name,
                        "archetypeTag": tag,
                        "isHero": p.seat_index == seat_idx,
                        "won": winner_seats.contains(&p.seat_index),
                        "netChips": p.chips - s0,
                    })
                })
                .collect();

            let client = self.http.clone();
            let auth_url = self.auth_service_url.clone();
            let secret = self.internal_secret.clone();
            let uid_clone = user_id.clone();
            tokio::spawn(async move {
                let _ = client
                    .post(format!("{auth_url}/internal/ledger/record-hand"))
                    .header("x-internal-secret", secret)
                    .timeout(Duration::from_secs(4))
                    .json(&serde_json::json!({
                        "userId": uid_clone,
                        "record": record,
                        "winrateDeltas": deltas,
                    }))
                    .send()
                    .await;
            });
        }
    }

    async fn broadcast_state(&mut self, chip_cues: Vec<ChipFlightCue>) {
        let room_summary = self.summary();
        let now_ms = Utc::now().timestamp_millis();
        let (turn_deadline_ms, turn_total_ms) = match self.turn_deadline {
            Some((inst, total)) => {
                let rem = inst.saturating_duration_since(Instant::now()).as_millis() as i64;
                (Some(now_ms + rem), Some(total as i64))
            }
            None => (None, None),
        };
        let auto_next_hand_ms = self.auto_deal_deadline.map(|inst| {
            let rem = inst.saturating_duration_since(Instant::now()).as_millis() as i64;
            now_ms + rem
        });

        let peer_snapshots: Vec<(Uuid, String, mpsc::UnboundedSender<ServerWsMessage>)> = self
            .peers
            .values()
            .map(|p| (p.conn_id, p.user_id.clone(), p.tx.clone()))
            .collect();

        for (_cid, user_id, tx) in peer_snapshots {
            let viewer_seat = self.seat_by_user.get(&user_id).copied();
            let mut masked = self.engine.state.masked_for_seat(viewer_seat);
            // Mark viewer's own seat as `is_hero = true` in their personalized view
            for p in &mut masked.players {
                p.is_hero = viewer_seat == Some(p.seat_index);
            }
            for e in &mut masked.action_log {
                e.is_hero = viewer_seat == Some(e.seat_index);
            }

            let legal_actions = viewer_seat.and_then(|s| self.engine.legal_actions(s));
            let projected_legal_actions =
                viewer_seat.and_then(|s| self.engine.projected_legal_actions(s));

            // Compute live 5-step GTO advice ONLY in Solo Practice (strictly disabled in Online Fair-Play)
            let mut live_advice = None;
            let mut is_preview_advice = false;
            if self.ai_support_enabled {
                if let Some(seat) = viewer_seat {
                    if !self.engine.state.is_hand_finished {
                        if let Some(ref leg) = legal_actions {
                            if let Some(adv) = AICoach::analyze_spot(
                                &self.engine.state,
                                seat,
                                leg,
                                &self.engine.range_model,
                                450,
                            ) {
                                self.last_advice_by_user.insert(user_id.clone(), adv.clone());
                                live_advice = Some(adv);
                            }
                        } else if let Some(ref proj) = projected_legal_actions {
                            if let Some(adv) = AICoach::analyze_spot(
                                &self.engine.state,
                                seat,
                                proj,
                                &self.engine.range_model,
                                240,
                            ) {
                                live_advice = Some(adv);
                                is_preview_advice = true;
                            }
                        }
                    }
                }
            }

            let pending_join_next_hand = self.queued_humans.iter().any(|(u, _)| u == &user_id);

            let _ = tx.send(ServerWsMessage::StateUpdate {
                room: room_summary.clone(),
                state: masked,
                viewer_seat_index: viewer_seat,
                legal_actions,
                projected_legal_actions,
                current_raiser_seat: self.current_raiser_seat,
                action_spotlight: self.action_spotlight.clone(),
                chip_cues: chip_cues.clone(),
                bot_drama_by_seat: self.bot_drama_by_seat.clone(),
                thinking_ai_seat: self.thinking_ai_seat,
                turn_deadline_ms,
                turn_total_ms,
                auto_next_hand_ms,
                live_advice,
                is_preview_advice,
                active_scenario: self.active_scenario.clone(),
                pending_join_next_hand,
                is_fast_forwarding: self.is_fast_forwarding,
            });
        }
    }
}
