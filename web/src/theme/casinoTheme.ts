import type {
  ActionDisplayKind,
  BotArchetype,
  CardDeckStyle,
  GradeRating,
  Position,
  Rank,
  Suit,
  TableConceptTheme,
} from '../types/poker';

export interface FeltPalette {
  name: string;
  shortLabel: string;
  backdropCenter: string;
  feltCenter: string;
  feltMid: string;
  feltEdge: string;
  railLight: string;
  railDark: string;
  trimAccent: string;
}

export const FELT_PALETTES: Record<TableConceptTheme, FeltPalette> = {
  monteCarloEmerald: {
    name: 'Monte-Carlo Emerald',
    shortLabel: 'Emerald',
    backdropCenter: 'rgb(13, 31, 28)',
    feltCenter: 'rgb(21, 93, 65)',
    feltMid: 'rgb(12, 64, 46)',
    feltEdge: 'rgb(5, 37, 27)',
    railLight: 'rgb(55, 34, 23)',
    railDark: 'rgb(28, 18, 13)',
    trimAccent: 'rgb(226, 185, 99)',
  },
  macauCrimson: {
    name: 'Macau Crimson VIP',
    shortLabel: 'Crimson',
    backdropCenter: 'rgb(36, 13, 18)',
    feltCenter: 'rgb(111, 22, 37)',
    feltMid: 'rgb(75, 13, 24)',
    feltEdge: 'rgb(42, 6, 13)',
    railLight: 'rgb(45, 29, 27)',
    railDark: 'rgb(22, 14, 14)',
    trimAccent: 'rgb(240, 184, 135)',
  },
  monacoMidnight: {
    name: 'Monaco Midnight',
    shortLabel: 'Midnight',
    backdropCenter: 'rgb(13, 20, 38)',
    feltCenter: 'rgb(23, 60, 107)',
    feltMid: 'rgb(14, 40, 75)',
    feltEdge: 'rgb(7, 23, 47)',
    railLight: 'rgb(42, 47, 56)',
    railDark: 'rgb(22, 25, 32)',
    trimAccent: 'rgb(213, 190, 129)',
  },
};

export const DECK_STYLE_LABELS: Record<CardDeckStyle, { name: string; shortLabel: string }> = {
  royalVelvet: { name: 'Royal Velvet (Custom)', shortLabel: 'Royal' },
  obsidianGold: { name: 'Obsidian Gold (Tối VIP)', shortLabel: 'Obsidian' },
  classicTournament: { name: 'Classic Pro (Tương phản cao)', shortLabel: 'Classic' },
};

export function suitColor(suit: Suit, fourColor: boolean): string {
  if (fourColor) {
    switch (suit) {
      case 'spades': return 'rgb(26, 28, 36)';
      case 'hearts': return 'rgb(217, 46, 61)';
      case 'diamonds': return 'rgb(31, 112, 235)';
      case 'clubs': return 'rgb(26, 143, 74)';
    }
  }
  return suit === 'hearts' || suit === 'diamonds' ? 'rgb(217, 46, 61)' : 'rgb(26, 28, 36)';
}

export function obsidianSuitColor(suit: Suit, fourColor: boolean): string {
  if (fourColor) {
    switch (suit) {
      case 'spades': return 'rgb(240, 242, 247)';
      case 'hearts': return 'rgb(255, 87, 102)';
      case 'diamonds': return 'rgb(82, 173, 255)';
      case 'clubs': return 'rgb(71, 224, 138)';
    }
  }
  return suit === 'hearts' || suit === 'diamonds' ? 'rgb(255, 87, 102)' : 'rgb(240, 242, 247)';
}

export function archetypeColor(arch: BotArchetype): string {
  switch (arch) {
    case 'gtoShark': return 'rgb(71, 168, 250)';
    case 'tag': return 'rgb(56, 194, 133)';
    case 'lag': return 'rgb(242, 140, 51)';
    case 'callingStation': return 'rgb(224, 184, 56)';
    case 'nit': return 'rgb(158, 168, 189)';
    case 'tricky': return 'rgb(184, 112, 240)';
  }
}

export function archetypeShortTag(arch: BotArchetype): string {
  switch (arch) {
    case 'gtoShark': return 'SHARK';
    case 'tag': return 'TAG';
    case 'lag': return 'LAG';
    case 'callingStation': return 'CS';
    case 'nit': return 'NIT';
    case 'tricky': return 'TRAP';
  }
}

export function gradeColor(rating: GradeRating): string {
  switch (rating) {
    case 'optimal': return 'var(--casino-emerald)';
    case 'good': return 'var(--casino-info)';
    case 'inaccuracy': return 'var(--casino-warning)';
    case 'mistake': return 'rgb(245, 112, 51)';
    case 'blunder': return 'var(--casino-danger)';
  }
}

export function gradeBadgeText(rating: GradeRating): string {
  switch (rating) {
    case 'optimal': return 'Chuẩn GTO';
    case 'good': return 'Tốt';
    case 'inaccuracy': return 'Hơi lệch';
    case 'mistake': return 'Sai lầm';
    case 'blunder': return 'Mất EV nặng';
  }
}

export function actionBadgeColor(kind: ActionDisplayKind): string {
  switch (kind) {
    case 'fold': return 'rgb(82, 82, 82)';
    case 'check': return 'rgb(56, 122, 168)';
    case 'call': return 'rgb(46, 153, 102)';
    case 'bet':
    case 'raise': return 'rgb(219, 138, 41)';
    case 'allIn': return 'rgb(214, 56, 66)';
    case 'smallBlind':
    case 'bigBlind': return 'rgb(71, 71, 71)';
  }
}

export function positionBadgeColor(pos: Position): string {
  switch (pos) {
    case 'BTN': return 'rgb(240, 194, 102)';
    case 'SB':
    case 'BB': return 'rgb(97, 179, 250)';
    case 'CO':
    case 'HJ': return 'rgb(66, 214, 143)';
    default: return 'rgb(194, 194, 194)';
  }
}

export function rankDisplayFace(rank: Rank): string {
  switch (rank) {
    case 'Two': return '2';
    case 'Three': return '3';
    case 'Four': return '4';
    case 'Five': return '5';
    case 'Six': return '6';
    case 'Seven': return '7';
    case 'Eight': return '8';
    case 'Nine': return '9';
    case 'Ten': return '10';
    case 'Jack': return 'J';
    case 'Queen': return 'Q';
    case 'King': return 'K';
    case 'Ace': return 'A';
  }
}

export function rankSymbol(rank: Rank): string {
  return rank === 'Ten' ? 'T' : rankDisplayFace(rank);
}

export function suitSymbol(suit: Suit): string {
  switch (suit) {
    case 'spades': return '♠';
    case 'hearts': return '♥';
    case 'diamonds': return '♦';
    case 'clubs': return '♣';
  }
}

export function cardShortName(card: { rank: Rank; suit: Suit }): string {
  return `${rankDisplayFace(card.rank)}${suitSymbol(card.suit)}`;
}

export function cardNotation(card: { rank: Rank; suit: Suit }): string {
  return `${rankSymbol(card.rank)}${card.suit[0]}`;
}
