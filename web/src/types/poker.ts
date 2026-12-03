export type Suit = 'clubs' | 'diamonds' | 'hearts' | 'spades';
export type Rank =
  | 'Two' | 'Three' | 'Four' | 'Five' | 'Six' | 'Seven' | 'Eight' | 'Nine'
  | 'Ten' | 'Jack' | 'Queen' | 'King' | 'Ace';

export interface Card {
  id: number;
  rank: Rank;
  suit: Suit;
}

export type TableSize = '8' | '9' | '10';
export type Position =
  | 'UTG' | 'UTG+1' | 'UTG+2' | 'MP' | 'LJ' | 'HJ' | 'CO' | 'BTN' | 'SB' | 'BB';

export type Street = 'preflop' | 'flop' | 'turn' | 'river';

export type PlayerAction =
  | { type: 'fold' }
  | { type: 'check' }
  | { type: 'call' }
  | { type: 'bet'; amount: number }
  | { type: 'raise'; amount: number }
  | { type: 'allIn' };

export type ActionDisplayKind =
  | 'fold' | 'check' | 'call' | 'bet' | 'raise' | 'allIn' | 'smallBlind' | 'bigBlind';

export interface ActionDisplay {
  kind: ActionDisplayKind;
  text: string;
}

export interface ActionEvent {
  id: string;
  street: Street;
  seatIndex: number;
  playerName: string;
  position: Position;
  isHero: boolean;
  action: PlayerAction;
  amountAdded: number;
  potAfter: number;
  displayText: string;
}

export interface LegalActions {
  canFold: boolean;
  canCheck: boolean;
  callAmount: number;
  canBet: boolean;
  canRaise: boolean;
  minBetOrRaiseTo: number;
  maxBetOrRaiseTo: number;
  canReopenBetting: boolean;
}

export interface PlayerHudStats {
  handsPlayed: number;
  handsWon: number;
  vpipHands: number;
  pfrHands: number;
  threeBetOpps: number;
  threeBetCount: number;
  cbetOpps: number;
  cbetCount: number;
  foldToCbetOpps: number;
  foldToCbetCount: number;
  betsAndRaises: number;
  calls: number;
  sawFlop: number;
  wentToShowdown: number;
  wonAtShowdown: number;
}

export type BotArchetype = 'gtoShark' | 'tag' | 'lag' | 'callingStation' | 'nit' | 'tricky';

export interface Player {
  seatIndex: number;
  userId: string | null;
  name: string;
  isHero: boolean;
  isHuman: boolean;
  isConnected: boolean;
  archetype: BotArchetype | null;
  position: Position;
  chips: number;
  totalBuyInChips: number;
  buyInCount: number;
  holeCards: Card[];
  currentStreetBet: number;
  totalHandContribution: number;
  isFolded: boolean;
  isAllIn: boolean;
  isSittingOut: boolean;
  revealedAtShowdown: boolean;
  lastAction: ActionDisplay | null;
  hud: PlayerHudStats;
}

export interface WinnerPayout {
  seatIndex: number;
  playerName: string;
  amountWonChips: number;
  handDescription: string;
  bestFiveCardIds: number[];
}

export interface DeckReveal {
  handNumber: number;
  serverSalt: string;
  deckOrderCsv: string;
  commitmentSha256: string;
}

export interface GameState {
  handNumber: number;
  tableSize: TableSize;
  smallBlind: number;
  bigBlind: number;
  street: Street;
  players: Player[];
  communityCards: Card[];
  committedPot: number;
  currentStreetBet: number;
  lastFullRaiseSize: number;
  buttonSeatIndex: number;
  smallBlindSeatIndex: number;
  bigBlindSeatIndex: number;
  currentActorSeatIndex: number | null;
  preflopRaiseCount: number;
  preflopAggressorSeat: number | null;
  isHandFinished: boolean;
  isRunoutPending: boolean;
  actionSeq: number;
  actionLog: ActionEvent[];
  winners: WinnerPayout[];
  handSummaryInsight: string;
  deckCommitment: string;
  deckReveal: DeckReveal | null;
}

export type DrillMode =
  | 'standardCash' | 'preflopFullRing' | 'facing3Bet' | 'cbetSpot' | 'multiwayPot' | 'shortStack';
export type BotSpeed = 'slow' | 'normal' | 'fast' | 'instant';
export type BotAggressionLevel = 'balanced' | 'aggressiveBluff' | 'maniac';
export type BotThinkingMode = 'fastHeuristic' | 'smartHybrid' | 'fullProAI';
export type CoachDisplayMode = 'guidedLive' | 'examMode';
export type TableConceptTheme = 'monteCarloEmerald' | 'macauCrimson' | 'monacoMidnight';
export type CardDeckStyle = 'royalVelvet' | 'obsidianGold' | 'classicTournament';
export type AppThemeMode = 'dark' | 'light' | 'system';
export type AppLanguage = 'vi' | 'en' | 'ja' | 'zh';
export type AppWorkspace = 'home' | 'table' | 'academy' | 'equity' | 'review';
export type SidebarTab = 'coach' | 'range' | 'history' | 'ledger';

export interface GameConfig {
  language: AppLanguage;
  themeMode: AppThemeMode;
  tableConcept: TableConceptTheme;
  cardDeckStyle: CardDeckStyle;
  tableSize: TableSize;
  drillMode: DrillMode;
  botSpeed: BotSpeed;
  botAggression: BotAggressionLevel;
  botThinkingMode: BotThinkingMode;
  coachMode: CoachDisplayMode;
  fourColorDeck: boolean;
  showBotArchetypes: boolean;
  showBotHud: boolean;
  autoRebuyBots: boolean;
  autoDealNextHand: boolean;
  soundEnabled: boolean;
  revealBotCardsAtEnd: boolean;
}

export type GradeRating = 'optimal' | 'good' | 'inaccuracy' | 'mistake' | 'blunder';

export interface DecisionGrade {
  id: string;
  street: Street;
  chosenAction: PlayerAction;
  recommendedAction: PlayerAction;
  rating: GradeRating;
  evLossChips: number;
  evLossBb: number;
  evLossVnd: number;
  feedbackVietnamese: string;
}

export interface ActionEvOption {
  id: string;
  label: string;
  action: PlayerAction;
  evChips: number;
  evBb: number;
  evVnd: number;
  isRecommended: boolean;
}

export interface CoachAdvice {
  spotTitle: string;
  recommendedAction: PlayerAction;
  frequencyMix: string;
  equityPct: number;
  potOddsPct: number;
  mdfPct: number;
  spr: number;
  outsCount: number;
  step1PositionContext: string;
  step2HandAndBoard: string;
  step3MathAndOdds: string;
  step4OpponentReads: string;
  step5RecommendationTitle: string;
  step5RecommendationBody: string;
  evOptions: ActionEvOption[];
}

export interface RevealedHand {
  seatIndex: number;
  playerName: string;
  position: Position;
  holeCards: Card[];
  handDescription: string;
}

export interface HandRecord {
  id: string;
  handNumber: number;
  timestamp: string;
  tableSize: number;
  heroPosition: Position;
  heroCards: Card[];
  communityCards: Card[];
  totalPotChips: number;
  heroNetChips: number;
  winners: WinnerPayout[];
  revealedHands: RevealedHand[];
  actionLog: ActionEvent[];
  heroGrades: DecisionGrade[];
  summaryInsight: string;
  deckReveal: DeckReveal | null;
}

export interface BankrollPoint {
  handNumber: number;
  cumulativeNetChips: number;
}

export interface PlayerWinrateRecord {
  id: string;
  name: string;
  archetypeTag: string;
  isHero: boolean;
  handsPlayed: number;
  handsWon: number;
  netChips: number;
}

export interface SessionStats {
  totalHands: number;
  heroNetChips: number;
  heroHud: PlayerHudStats;
  decisionGrades: DecisionGrade[];
  bankrollHistory: BankrollPoint[];
  playerWinrates: PlayerWinrateRecord[];
  completedLessonIds: string[];
}

export interface RoomSummary {
  code: string;
  name: string;
  hostName: string;
  tableSize: TableSize;
  humanCount: number;
  botCount: number;
  spectatorCount: number;
  isPrivate: boolean;
  autoFillBots: boolean;
  drillMode: DrillMode;
  botThinkingMode: BotThinkingMode;
  botAggression: BotAggressionLevel;
  handNumber: number;
  stakesLabel: string;
  isSoloPractice: boolean;
  aiSupportEnabled: boolean;
}

export interface TableChatEntry {
  id: string;
  senderName: string;
  seatIndex: number | null;
  text: string;
  timestamp: string;
}

export interface ActionSpotlight {
  seatIndex: number;
  playerName: string;
  position: Position;
  kind: ActionDisplayKind;
  title: string;
  subtitle: string;
}

export type ChipFlightRoute =
  | { kind: 'seatToBetSpot'; seatIndex: number }
  | { kind: 'betSpotToPot'; seatIndex: number }
  | { kind: 'potToWinner'; seatIndex: number };

export interface ChipFlightCue {
  id: string;
  route: ChipFlightRoute;
  amount: number;
  isAggressive: boolean;
}

export interface CustomTrainingScenario {
  id: string;
  source: string;
  title: string;
  description: string;
  coachGoal: string;
  heroPosition: Position;
  heroCardNotations: string[];
  boardNotations: string[];
  opponentCount: number;
  potChips: number;
  villainBetChips: number;
  heroStackChips: number;
}

export interface LeakReport {
  id: string;
  severity: 'high' | 'medium' | 'good';
  tag: string;
  title: string;
  detail: string;
  fixTip: string;
}

export interface PokerLesson {
  id: string;
  category: string;
  difficulty: string;
  estimatedMinutes: number;
  title: string;
  subtitle: string;
  targetLeakTags: string[];
  recommendedDrill: DrillMode;
  keyTakeaways: string[];
  tableExampleVn: string;
  quizQuestion: string;
  quizOptions: string[];
  correctOptionIndex: number;
  quizExplanation: string;
  practiceScenario: CustomTrainingScenario;
}

export interface PersonalizedLearningPlan {
  headline: string;
  summary: string;
  recommendedDrill: DrillMode;
  detectedLeaks: LeakReport[];
  recommendedLessons: PokerLesson[];
  suggestedScenarios: CustomTrainingScenario[];
}

export interface RangeCell {
  code: string;
  row: number;
  col: number;
  action: 'raise' | 'mixed' | 'call' | 'fold';
  frequency: number;
  powerScore: number;
}

export interface EquityCalculationReport {
  equityPct: number;
  winPct: number;
  tiePct: number;
  losePct: number;
  currentHandDescription: string;
  outsCount: number;
  ruleOf2And4Pct: number;
  drawDescription: string;
  requiredPotOddsPct: number;
  evOfCallChips: number;
  callVerdict: string;
  iterations: number;
}

export interface HandTimelineItem {
  id: string;
  event: ActionEvent;
  matchedGrade: DecisionGrade | null;
}

export interface HandReviewReport {
  record: HandRecord;
  overallScore: number;
  headline: string;
  goodHighlights: string[];
  mistakesToFix: string[];
  actionTimeline: HandTimelineItem[];
  suggestedLessonId: string;
  replayScenario: CustomTrainingScenario;
}

export interface AITextBlock {
  id: number;
  kind: 'heading' | 'bullet' | 'subBullet' | 'paragraph';
  leadIn: string | null;
  body: string;
}

export interface UserProfile {
  id: string;
  username: string;
  displayName: string;
  isGuest: boolean;
  config: GameConfig;
}

export type PreAction =
  | { kind: 'checkFold' }
  | { kind: 'checkOnly' }
  | { kind: 'callAmount'; amount: number }
  | { kind: 'betOrRaise'; amount: number }
  | { kind: 'followAI' };

export type ServerWsMessage =
  | { type: 'joined'; room: RoomSummary; seatIndex: number | null; userId: string; chat: TableChatEntry[] }
  | { type: 'error'; message: string }
  | {
      type: 'stateUpdate';
      room: RoomSummary;
      state: GameState;
      viewerSeatIndex: number | null;
      legalActions: LegalActions | null;
      projectedLegalActions: LegalActions | null;
      currentRaiserSeat: number | null;
      actionSpotlight: ActionSpotlight | null;
      chipCues: ChipFlightCue[];
      botDramaBySeat: Record<number, string>;
      thinkingAiSeat: number | null;
      turnDeadlineMs: number | null;
      turnTotalMs: number | null;
      autoNextHandMs: number | null;
      liveAdvice: CoachAdvice | null;
      isPreviewAdvice: boolean;
      activeScenario: CustomTrainingScenario | null;
      pendingJoinNextHand: boolean;
      isFastForwarding: boolean;
    }
  | { type: 'decisionGraded'; grade: DecisionGrade }
  | { type: 'chatBroadcast'; entry: TableChatEntry }
  | { type: 'handCompleted'; record: HandRecord }
  | { type: 'pong' };
