use rand::RngCore;
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suit {
    Clubs = 0,
    Diamonds = 1,
    Hearts = 2,
    Spades = 3,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Suit::Clubs),
            1 => Some(Suit::Diamonds),
            2 => Some(Suit::Hearts),
            3 => Some(Suit::Spades),
            _ => None,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }

    pub fn letter(self) -> char {
        match self {
            Suit::Clubs => 'c',
            Suit::Diamonds => 'd',
            Suit::Hearts => 'h',
            Suit::Spades => 's',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank {
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Jack = 11,
    Queen = 12,
    King = 13,
    Ace = 14,
}

impl Rank {
    pub const ALL_DESC: [Rank; 13] = [
        Rank::Ace,
        Rank::King,
        Rank::Queen,
        Rank::Jack,
        Rank::Ten,
        Rank::Nine,
        Rank::Eight,
        Rank::Seven,
        Rank::Six,
        Rank::Five,
        Rank::Four,
        Rank::Three,
        Rank::Two,
    ];

    pub const ALL_ASC: [Rank; 13] = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            2 => Some(Rank::Two),
            3 => Some(Rank::Three),
            4 => Some(Rank::Four),
            5 => Some(Rank::Five),
            6 => Some(Rank::Six),
            7 => Some(Rank::Seven),
            8 => Some(Rank::Eight),
            9 => Some(Rank::Nine),
            10 => Some(Rank::Ten),
            11 => Some(Rank::Jack),
            12 => Some(Rank::Queen),
            13 => Some(Rank::King),
            14 => Some(Rank::Ace),
            _ => None,
        }
    }

    pub fn bit_index(self) -> u8 {
        (self as u8) - 2
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "T",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }

    pub fn display_face(self) -> &'static str {
        if self == Rank::Ten {
            "10"
        } else {
            self.symbol()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Card {
    pub id: u8,
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Self {
        let id = (rank as u8 - 2) * 4 + (suit as u8);
        Self { id, rank, suit }
    }

    pub fn from_id(id: u8) -> Option<Self> {
        if id >= 52 {
            return None;
        }
        let rank = Rank::from_u8((id / 4) + 2)?;
        let suit = Suit::from_u8(id % 4)?;
        Some(Self { id, rank, suit })
    }

    pub fn from_notation(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed.len() < 2 {
            return None;
        }
        let mut chars = trimmed.chars();
        let last = chars.next_back()?;
        let suit = match last {
            'c' | 'C' | '♣' => Suit::Clubs,
            'd' | 'D' | '♦' => Suit::Diamonds,
            'h' | 'H' | '♥' => Suit::Hearts,
            's' | 'S' | '♠' => Suit::Spades,
            _ => return None,
        };
        let rank_str: String = chars.collect();
        let rank = match rank_str.to_uppercase().as_str() {
            "2" => Rank::Two,
            "3" => Rank::Three,
            "4" => Rank::Four,
            "5" => Rank::Five,
            "6" => Rank::Six,
            "7" => Rank::Seven,
            "8" => Rank::Eight,
            "9" => Rank::Nine,
            "T" | "10" => Rank::Ten,
            "J" => Rank::Jack,
            "Q" => Rank::Queen,
            "K" => Rank::King,
            "A" => Rank::Ace,
            _ => return None,
        };
        Some(Self::new(rank, suit))
    }

    pub fn notation(self) -> String {
        format!("{}{}", self.rank.symbol(), self.suit.letter())
    }

    pub fn short_name(self) -> String {
        format!("{}{}", self.rank.display_face(), self.suit.symbol())
    }
}

impl Ord for Card {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank.cmp(&other.rank).then(self.suit.cmp(&other.suit))
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.short_name())
    }
}

/// Deterministic SplitMix64 PRNG matching `poker-trainer-macos` for tests and Monte Carlo simulations.
#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    #[inline]
    pub fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % bound
    }
}

/// Cryptographically shuffled 52-card deck (CSPRNG ChaCha20Rng from OsRng in production,
/// or SplitMix64 deterministic seed in tests).
#[derive(Debug, Clone)]
pub struct Deck {
    cards: Vec<Card>,
    initial_order: Vec<Card>,
}

impl Deck {
    pub fn new_shuffled_crypto() -> Self {
        let mut rng = ChaCha20Rng::from_entropy();
        let mut cards: Vec<Card> = (0..52).filter_map(Card::from_id).collect();
        // Unbiased Fisher-Yates shuffle using CSPRNG
        for i in (1..cards.len()).rev() {
            let j = Self::uniform_below_crypto(&mut rng, i + 1);
            cards.swap(i, j);
        }
        let initial_order = cards.clone();
        Self {
            cards,
            initial_order,
        }
    }

    pub fn new_shuffled_seeded(seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let mut cards: Vec<Card> = (0..52).filter_map(Card::from_id).collect();
        for i in (1..cards.len()).rev() {
            let j = rng.next_usize(i + 1);
            cards.swap(i, j);
        }
        let initial_order = cards.clone();
        Self {
            cards,
            initial_order,
        }
    }

    fn uniform_below_crypto(rng: &mut ChaCha20Rng, bound: usize) -> usize {
        let bound_u64 = bound as u64;
        let zone = u64::MAX - (u64::MAX % bound_u64);
        loop {
            let v = rng.next_u64();
            if v < zone {
                return (v % bound_u64) as usize;
            }
        }
    }

    pub fn draw(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    pub fn draw_n(&mut self, count: usize) -> Vec<Card> {
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            if let Some(c) = self.draw() {
                out.push(c);
            }
        }
        out
    }

    pub fn remove_cards(&mut self, to_remove: &[Card]) {
        self.cards
            .retain(|c| !to_remove.iter().any(|r| r.id == c.id));
    }

    pub fn initial_order_notations(&self) -> Vec<String> {
        self.initial_order.iter().map(|c| c.notation()).collect()
    }

    pub fn remaining(&self) -> usize {
        self.cards.len()
    }
}

/// Home-game stakes & dual Chip / Buy-In / VND formatting matching `poker-trainer-macos`.
pub struct PokerCurrency;

impl PokerCurrency {
    pub const SMALL_BLIND: i64 = 5;
    pub const BIG_BLIND: i64 = 10;
    pub const BUY_IN_CHIPS: i64 = 1_000;
    pub const BUY_IN_VND: i64 = 20_000;
    pub const VND_PER_CHIP: i64 = 20;

    pub fn chips_to_vnd(chips: i64) -> i64 {
        chips * Self::VND_PER_CHIP
    }

    pub fn chips_to_bb(chips: i64) -> f64 {
        chips as f64 / Self::BIG_BLIND as f64
    }

    pub fn chips_to_buy_ins(chips: i64) -> f64 {
        chips as f64 / Self::BUY_IN_CHIPS as f64
    }

    pub fn format_grouped(value: i64) -> String {
        let s = value.abs().to_string();
        if s.len() <= 3 {
            return s;
        }
        let mut out = String::with_capacity(s.len() + s.len() / 3);
        for (i, ch) in s.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        out.chars().rev().collect()
    }

    pub fn format_chips(chips: i64, signed: bool) -> String {
        let formatted = Self::format_grouped(chips);
        if chips < 0 {
            format!("-${formatted}")
        } else if signed && chips > 0 {
            format!("+${formatted}")
        } else {
            format!("${formatted}")
        }
    }

    pub fn format_vnd(vnd: i64, compact: bool, signed: bool) -> String {
        let abs = vnd.abs();
        let prefix = if vnd < 0 {
            "-"
        } else if signed && vnd > 0 {
            "+"
        } else {
            ""
        };
        if !compact {
            return format!("{prefix}{}₫", Self::format_grouped(abs));
        }
        if abs < 1_000 {
            return format!("{prefix}{abs}₫");
        }
        let k = abs as f64 / 1_000.0;
        if abs % 1_000 == 0 {
            format!("{prefix}{}k", abs / 1_000)
        } else if (abs * 10) % 1_000 == 0 {
            format!("{prefix}{k:.1}k")
        } else {
            format!("{prefix}{k:.2}k")
        }
    }

    pub fn format_dual(chips: i64, signed: bool) -> String {
        format!(
            "{} ({})",
            Self::format_chips(chips, signed),
            Self::format_vnd(Self::chips_to_vnd(chips), true, signed)
        )
    }

    pub fn format_buy_ins(chips: i64, signed: bool) -> String {
        let bi = Self::chips_to_buy_ins(chips);
        let prefix = if bi < -0.004 {
            "-"
        } else if signed && bi > 0.004 {
            "+"
        } else {
            ""
        };
        let raw = format!("{:.2}", bi.abs());
        let stripped = raw
            .strip_suffix(".00")
            .or_else(|| raw.strip_suffix('0'))
            .unwrap_or(&raw);
        format!("{prefix}{stripped} BI")
    }

    pub fn format_bb_value(bb: f64, signed: bool) -> String {
        let abs = bb.abs();
        let prefix = if bb < -0.005 {
            "-"
        } else if signed && bb > 0.005 {
            "+"
        } else {
            ""
        };
        let rounded = abs.round();
        if (abs - rounded).abs() < 0.05 {
            format!("{prefix}{} BB", rounded as i64)
        } else {
            format!("{prefix}{abs:.1} BB")
        }
    }

    pub fn format_bb(chips: i64, signed: bool) -> String {
        Self::format_bb_value(Self::chips_to_bb(chips), signed)
    }
}
