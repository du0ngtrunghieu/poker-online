import type {
  AITextBlock,
  BotAggressionLevel,
  BotSpeed,
  BotThinkingMode,
  CoachAdvice,
  DrillMode,
  EquityCalculationReport,
  GameConfig,
  HandRecord,
  HandReviewReport,
  PersonalizedLearningPlan,
  Position,
  RangeCell,
  RoomSummary,
  SessionStats,
  TableSize,
  UserProfile,
} from '../types/poker';

async function apiFetch<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    credentials: 'include',
    ...init,
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers ?? {}),
    },
  });
  if (!res.ok) {
    let errMsg = `HTTP ${res.status}`;
    try {
      const data = await res.json();
      if (data?.error) errMsg = data.error;
    } catch {
      // ignore
    }
    throw new Error(errMsg);
  }
  return res.json() as Promise<T>;
}

export const api = {
  me: () => apiFetch<{ user: UserProfile; token: string }>('/api/auth/me'),
  guest: (displayName?: string) =>
    apiFetch<{ user: UserProfile; token: string }>('/api/auth/guest', {
      method: 'POST',
      body: JSON.stringify({ displayName }),
    }),
  register: (username: string, password: string, displayName?: string) =>
    apiFetch<{ user: UserProfile; token: string }>('/api/auth/register', {
      method: 'POST',
      body: JSON.stringify({ username, password, displayName }),
    }),
  login: (username: string, password: string) =>
    apiFetch<{ user: UserProfile; token: string }>('/api/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    }),
  logout: () => apiFetch<{ ok: boolean }>('/api/auth/logout', { method: 'POST' }),
  saveConfig: (config: GameConfig) =>
    apiFetch<GameConfig>('/api/auth/config', {
      method: 'POST',
      body: JSON.stringify(config),
    }),

  getStats: () => apiFetch<SessionStats>('/api/stats/me'),
  resetStats: () => apiFetch<SessionStats>('/api/stats/reset', { method: 'POST' }),
  completeLesson: (lessonId: string) =>
    apiFetch<SessionStats>('/api/stats/lesson-complete', {
      method: 'POST',
      body: JSON.stringify({ lessonId }),
    }),
  getHands: () => apiFetch<HandRecord[]>('/api/hands'),

  listRooms: () => apiFetch<RoomSummary[]>('/api/rooms'),
  createRoom: (payload: {
    name?: string;
    pin?: string;
    tableSize: TableSize;
    autoFillBots: boolean;
    drillMode: DrillMode;
    botThinkingMode: BotThinkingMode;
    botAggression: BotAggressionLevel;
    botSpeed: BotSpeed;
    autoDealNextHand: boolean;
  }) =>
    apiFetch<RoomSummary>('/api/rooms', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  quickJoin: (payload: {
    tableSize: TableSize;
    drillMode: DrillMode;
    botThinkingMode: BotThinkingMode;
    soloPractice: boolean;
  }) =>
    apiFetch<RoomSummary>('/api/rooms/quick-join', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),

  getRange: (position: Position, tableSize: TableSize) =>
    apiFetch<RangeCell[]>('/api/ai/range', {
      method: 'POST',
      body: JSON.stringify({ position, tableSize }),
    }),
  getAcademy: (stats: SessionStats) =>
    apiFetch<PersonalizedLearningPlan>('/api/ai/academy', {
      method: 'POST',
      body: JSON.stringify({ stats }),
    }),
  calcEquity: (payload: {
    heroCards: string[];
    boardCards: string[];
    villainPreset: 'random100' | 'tight12' | 'tag18' | 'loose32' | 'specificHand';
    villainSpecificCards: string[];
    opponentCount: number;
    potChips: number;
    toCallChips: number;
    iterations?: number;
  }) =>
    apiFetch<EquityCalculationReport>('/api/ai/equity', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  reviewHand: (record: HandRecord) =>
    apiFetch<HandReviewReport>('/api/ai/review', {
      method: 'POST',
      body: JSON.stringify({ record }),
    }),
  askAi: (payload: {
    question: string;
    context: string;
    advice?: CoachAdvice | null;
    llmEndpoint?: string;
    llmModel?: string;
    llmApiKey?: string;
  }) =>
    apiFetch<{ text: string; blocks: AITextBlock[]; source: string; cached: boolean }>('/api/ai/ask', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export function buildRoomWsUrl(code: string, token: string, pin?: string, spectate?: boolean): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  const params = new URLSearchParams();
  if (token) params.set('token', token);
  if (pin) params.set('pin', pin);
  if (spectate) params.set('spectate', 'true');
  return `${proto}//${window.location.host}/ws/rooms/${encodeURIComponent(code)}?${params.toString()}`;
}
