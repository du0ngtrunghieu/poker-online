import React, { useEffect, useState } from 'react';
import {
  Brain,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Circle,
  Clock,
  FileSearch,
  GraduationCap,
  Grid3X3,
  Hand,
  ListOrdered,
  Loader2,
  RotateCcw,
  Send,
  Settings,
  ShieldCheck,
  Sparkles,
  Wallet,
} from 'lucide-react';
import type {
  CoachAdvice,
  CustomTrainingScenario,
  GameConfig,
  GameState,
  HandRecord,
  PlayerAction,
  Position,
  RangeCell,
  SessionStats,
  SidebarTab,
} from '../types/poker';
import { api } from '../api/client';
import { getL10n, PokerCurrency } from '../i18n/localization';
import { cardShortName, gradeBadgeText, gradeColor } from '../theme/casinoTheme';
import { StreamingAIText } from './StreamingAIText';

interface QAMessage {
  id: string;
  isUser: boolean;
  text: string;
}

const QUICK_TOPICS = [
  'Tại sao nên làm vậy?',
  'Range đối thủ?',
  'Giải thích Pot Odds & Outs',
];

const RFI_POSITIONS: Record<'8' | '9' | '10', Position[]> = {
  '8': ['UTG', 'UTG+1', 'LJ', 'HJ', 'CO', 'BTN', 'SB'],
  '9': ['UTG', 'UTG+1', 'UTG+2', 'LJ', 'HJ', 'CO', 'BTN', 'SB'],
  '10': ['UTG', 'UTG+1', 'UTG+2', 'MP', 'LJ', 'HJ', 'CO', 'BTN', 'SB'],
};

interface AICoachSidebarProps {
  state: GameState;
  config: GameConfig;
  aiSupportEnabled: boolean;
  stats: SessionStats;
  handHistory: HandRecord[];
  viewerSeatIndex: number | null;
  selectedTab: SidebarTab;
  onSelectTab: (tab: SidebarTab) => void;
  liveAdvice: CoachAdvice | null;
  isPreviewAdvice: boolean;
  examHintRevealed: boolean;
  onRevealExamHint: () => void;
  onPerformAction: (action: PlayerAction) => void;
  onOpenSettings: () => void;
  onOpenHandReview: (handId: string) => void;
  onLaunchScenario: (scenario: CustomTrainingScenario) => void;
  llmSettings: { endpoint: string; model: string; apiKey: string };
}

export const AICoachSidebar: React.FC<AICoachSidebarProps> = ({
  state,
  config,
  aiSupportEnabled,
  stats,
  handHistory,
  viewerSeatIndex,
  selectedTab,
  onSelectTab,
  liveAdvice,
  isPreviewAdvice,
  examHintRevealed,
  onRevealExamHint,
  onPerformAction,
  onOpenSettings,
  onOpenHandReview,
  onLaunchScenario,
  llmSettings,
}) => {
  const l10n = getL10n(config.language);
  const [showDetailedSteps, setShowDetailedSteps] = useState(false);
  const [qaMessages, setQaMessages] = useState<QAMessage[]>([]);
  const [chatInput, setChatInput] = useState('');
  const [isAsking, setIsAsking] = useState(false);
  const [deepInsight, setDeepInsight] = useState<string | null>(null);
  const [deepSource, setDeepSource] = useState<string>('GTO Engine');
  const [loadingDeep, setLoadingDeep] = useState(false);

  // Range tab state
  const [rangePos, setRangePos] = useState<Position>('BTN');
  const [rangeCells, setRangeCells] = useState<RangeCell[]>([]);

  // History expand state
  const [expandedHandId, setExpandedHandId] = useState<string | null>(null);

  useEffect(() => {
    setDeepInsight(null);
  }, [state.handNumber, state.street]);

  const effectiveTab: SidebarTab =
    !aiSupportEnabled && (selectedTab === 'coach' || selectedTab === 'range')
      ? 'history'
      : selectedTab;

  useEffect(() => {
    if (!aiSupportEnabled || effectiveTab !== 'range') return;
    let cancelled = false;
    api
      .getRange(rangePos, config.tableSize)
      .then((cells) => {
        if (!cancelled) setRangeCells(cells);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [aiSupportEnabled, effectiveTab, rangePos, config.tableSize]);

  const localPlayer =
    viewerSeatIndex !== null
      ? (state.players.find((p) => p.seatIndex === viewerSeatIndex) ?? null)
      : null;
  const isHeroTurn =
    !state.isHandFinished &&
    viewerSeatIndex !== null &&
    state.currentActorSeatIndex === viewerSeatIndex;
  const heroCanPreAct =
    localPlayer !== null && !state.isHandFinished && !isHeroTurn && !localPlayer.isFolded && !localPlayer.isAllIn;

  const buildSpotContext = () => {
    const heroCards = localPlayer?.holeCards.map(cardShortName).join(' ') ?? 'Hidden';
    const board = state.communityCards.map(cardShortName).join(' ') || 'Preflop';
    const pot = state.committedPot + state.players.reduce((a, p) => a + p.currentStreetBet, 0);
    return `Hand #${state.handNumber} | Street: ${state.street.toUpperCase()} | Hero ${localPlayer?.position ?? ''} [${heroCards}] | Board: [${board}] | Pot: $${pot}`;
  };

  const handleDeepAnalyze = async () => {
    setLoadingDeep(true);
    try {
      const res = await api.askAi({
        question: 'Phân tích nhanh 3 gạch đầu dòng ngắn gọn: hành động tối ưu, lý do EV & kế hoạch vòng sau.',
        context: buildSpotContext(),
        advice: liveAdvice,
        llmEndpoint: llmSettings.endpoint || undefined,
        llmModel: llmSettings.model || undefined,
        llmApiKey: llmSettings.apiKey || undefined,
      });
      setDeepInsight(res.text);
      setDeepSource(res.source);
    } catch (err) {
      setDeepInsight(`Không gọi được AI: ${(err as Error).message}`);
    } finally {
      setLoadingDeep(false);
    }
  };

  const handleAskQuestion = async (question: string) => {
    const trimmed = question.trim();
    if (!trimmed || isAsking) return;
    setChatInput('');
    setQaMessages((prev) => [...prev, { id: crypto.randomUUID(), isUser: true, text: trimmed }]);
    setIsAsking(true);
    try {
      const res = await api.askAi({
        question: trimmed,
        context: buildSpotContext(),
        advice: liveAdvice,
        llmEndpoint: llmSettings.endpoint || undefined,
        llmModel: llmSettings.model || undefined,
        llmApiKey: llmSettings.apiKey || undefined,
      });
      setQaMessages((prev) => [...prev, { id: crypto.randomUUID(), isUser: false, text: res.text }]);
    } catch (err) {
      setQaMessages((prev) => [
        ...prev,
        { id: crypto.randomUUID(), isUser: false, text: `Lỗi: ${(err as Error).message}` },
      ]);
    } finally {
      setIsAsking(false);
    }
  };

  const tabs: Array<{ id: SidebarTab; title: string; icon: React.ReactNode }> = aiSupportEnabled
    ? [
        { id: 'coach', title: l10n.tabCoach, icon: <Brain size={12} /> },
        { id: 'range', title: l10n.tabRange, icon: <Grid3X3 size={12} /> },
        { id: 'history', title: l10n.tabHistory, icon: <Clock size={12} /> },
        { id: 'ledger', title: l10n.tabLedger, icon: <Wallet size={12} /> },
      ]
    : [
        { id: 'history', title: l10n.tabHistory, icon: <Clock size={12} /> },
        { id: 'ledger', title: l10n.tabLedger, icon: <Wallet size={12} /> },
      ];

  const actionAccent = (action: PlayerAction) => {
    switch (action.type) {
      case 'fold': return 'var(--casino-danger)';
      case 'check':
      case 'call': return 'var(--casino-info)';
      case 'bet':
      case 'raise': return 'var(--casino-emerald)';
      case 'allIn': return 'var(--casino-gold)';
    }
  };

  const actionShortPill = (action: PlayerAction) => {
    switch (action.type) {
      case 'fold': return 'FOLD';
      case 'check': return 'CHECK';
      case 'call': return 'CALL';
      case 'bet': return `BET $${action.amount}`;
      case 'raise': return `RAISE $${action.amount}`;
      case 'allIn': return 'ALL-IN';
    }
  };

  // Canonical code of viewer's current hand for Range 13x13 highlighting
  const heroCanonCode = (() => {
    if (!localPlayer || localPlayer.holeCards.length !== 2) return null;
    const order = ['Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight', 'Nine', 'Ten', 'Jack', 'Queen', 'King', 'Ace'];
    const sym = (r: string) =>
      ({ Two: '2', Three: '3', Four: '4', Five: '5', Six: '6', Seven: '7', Eight: '8', Nine: '9', Ten: 'T', Jack: 'J', Queen: 'Q', King: 'K', Ace: 'A' }[r] ?? '');
    const [a, b] = localPlayer.holeCards;
    const ia = order.indexOf(a.rank);
    const ib = order.indexOf(b.rank);
    if (ia === ib) return `${sym(a.rank)}${sym(b.rank)}`;
    const hi = ia > ib ? a : b;
    const lo = ia > ib ? b : a;
    return `${sym(hi.rank)}${sym(lo.rank)}${a.suit === b.suit ? 's' : 'o'}`;
  })();

  const netChips = localPlayer ? localPlayer.chips - localPlayer.totalBuyInChips : stats.heroNetChips;

  return (
    <aside
      className="flex h-full w-[380px] xl:w-[400px] shrink-0 flex-col"
      style={{
        background: 'var(--casino-surface)',
        borderLeft: '1px solid var(--casino-border)',
      }}
    >
      {/* Segmented Sidebar Tabs */}
      <div
        className={`grid ${aiSupportEnabled ? 'grid-cols-4' : 'grid-cols-2'} gap-1 p-1.5`}
        style={{ borderBottom: '1px solid var(--casino-border)' }}
      >
        {tabs.map((tab) => {
          const active = effectiveTab === tab.id;
          return (
            <button
              key={tab.id}
              onClick={() => onSelectTab(tab.id)}
              className="flex min-h-[30px] items-center justify-center gap-1 rounded-[7px] px-1 text-[10.5px] transition active:scale-95"
              style={{
                background: active ? 'var(--casino-surface-elevated)' : 'transparent',
                color: active ? 'var(--casino-gold)' : 'var(--casino-text-secondary)',
                fontWeight: active ? 700 : 500,
                border: active
                  ? '1px solid color-mix(in srgb, var(--casino-gold) 45%, transparent)'
                  : '1px solid transparent',
              }}
            >
              {tab.icon}
              <span className="truncate">{tab.title}</span>
            </button>
          );
        })}
      </div>

      {/* Fair-Play Notice in Online Mode */}
      {!aiSupportEnabled && (
        <div
          className="flex items-center gap-2 px-3 py-2 text-[11px] font-semibold text-amber-300"
          style={{
            background: 'color-mix(in srgb, var(--casino-gold) 10%, var(--casino-surface-elevated))',
            borderBottom: '1px solid var(--casino-border)',
          }}
        >
          <ShieldCheck size={14} className="shrink-0 text-amber-300" />
          <span>Chế độ Online Fair-Play — Đã tắt AI Coach &amp; GTO Range</span>
        </div>
      )}

      {/* Tab Body */}
      {aiSupportEnabled && effectiveTab === 'coach' && (
        <div className="flex min-h-0 flex-1 flex-col">
          {/* Status bar */}
          <div
            className="flex items-center gap-2 px-2.5 py-1.5"
            style={{
              background: 'var(--casino-surface-elevated)',
              borderBottom: '1px solid var(--casino-border)',
            }}
          >
            <span className="h-2 w-2 rounded-full bg-[var(--casino-emerald)]" />
            <span className="font-mono-num truncate text-[10.5px] font-semibold text-[var(--casino-text)]">
              {llmSettings.endpoint && llmSettings.apiKey
                ? `AI · ${llmSettings.model || 'Custom LLM'}`
                : 'Rust GTO Engine · Local 0ms'}
            </span>
            <div className="flex-1" />
            <button
              onClick={onOpenSettings}
              className="flex h-6 w-6 items-center justify-center rounded-md border border-[var(--casino-border)] bg-[var(--casino-surface)] text-[var(--casino-text-secondary)]"
            >
              <Settings size={11} />
            </button>
          </div>

          {/* Scrollable Coach Dashboard */}
          <div className="flex-1 space-y-2.5 overflow-y-auto p-3">
            {(isHeroTurn || heroCanPreAct) && liveAdvice ? (
              config.coachMode === 'examMode' && !examHintRevealed ? (
                <div className="space-y-2 rounded-[10px] bg-[var(--casino-surface-elevated)] p-3">
                  <div className="flex items-center gap-1.5 text-[12.5px] font-bold text-[var(--casino-gold)]">
                    <GraduationCap size={14} />
                    <span>{l10n.coachExamShort}</span>
                  </div>
                  <p className="text-[11.5px] text-[var(--casino-text-secondary)]">
                    Tự đánh giá Vị trí, Pot Odds &amp; Range đối thủ trước khi mở gợi ý. AI sẽ chấm EV ngay sau khi bạn ra quyết định.
                  </p>
                  <button
                    onClick={onRevealExamHint}
                    className="rounded-lg px-3 py-1.5 text-[11.5px] font-bold text-black"
                    style={{ background: 'var(--casino-gold)' }}
                  >
                    Hiện gợi ý ngay
                  </button>
                </div>
              ) : (
                <>
                  {/* 1. Spotlight Recommendation Card */}
                  {(() => {
                    const accent = actionAccent(liveAdvice.recommendedAction);
                    return (
                      <div
                        className="space-y-2 rounded-[11px] p-2.5"
                        style={{
                          background: `linear-gradient(135deg, color-mix(in srgb, ${accent} 16%, transparent), var(--casino-surface-elevated))`,
                          border: `1.4px solid color-mix(in srgb, ${accent} 58%, transparent)`,
                        }}
                      >
                        <div className="flex items-center gap-1.5">
                          {isPreviewAdvice ? (
                            <span
                              className="flex items-center gap-1 rounded-full px-2 py-0.5 text-[9.5px] font-bold"
                              style={{
                                background: 'color-mix(in srgb, var(--casino-info) 18%, transparent)',
                                color: 'var(--casino-info)',
                              }}
                            >
                              <Loader2 size={9} className="animate-spin" />
                              DỰ KIẾN
                            </span>
                          ) : (
                            <span
                              className="rounded-full px-2 py-0.5 text-[9.5px] font-extrabold text-black"
                              style={{ background: accent }}
                            >
                              KHUYẾN NGHỊ TỐI ƯU
                            </span>
                          )}
                          <span className="truncate text-[10.5px] font-semibold text-[var(--casino-text-secondary)]">
                            {liveAdvice.spotTitle}
                          </span>
                          <span
                            className="font-mono-num ml-auto shrink-0 text-[10px] font-bold"
                            style={{ color: accent }}
                          >
                            {liveAdvice.frequencyMix}
                          </span>
                        </div>

                        <div className="flex items-center gap-2">
                          <span
                            className="shrink-0 rounded-full px-2.5 py-0.5 text-[11.5px] font-black"
                            style={{
                              background: `color-mix(in srgb, ${accent} 20%, transparent)`,
                              color: accent,
                              border: `1px solid color-mix(in srgb, ${accent} 65%, transparent)`,
                            }}
                          >
                            {actionShortPill(liveAdvice.recommendedAction)}
                          </span>
                          <div className="text-[13px] font-extrabold leading-snug text-[var(--casino-text)]">
                            {liveAdvice.step5RecommendationTitle}
                          </div>
                        </div>

                        <p className="text-[11.5px] leading-relaxed text-[var(--casino-text-secondary)]">
                          {liveAdvice.step5RecommendationBody}
                        </p>

                        {/* Metric Pills */}
                        <div className="flex flex-wrap items-center gap-1.5 pt-0.5">
                          <MetricPill
                            label="EQUITY"
                            value={`${liveAdvice.equityPct.toFixed(1)}%`}
                            color="var(--casino-emerald)"
                          />
                          {liveAdvice.potOddsPct > 0 && (
                            <MetricPill
                              label="POT ODDS"
                              value={`${liveAdvice.potOddsPct.toFixed(1)}%`}
                              color="var(--casino-gold)"
                            />
                          )}
                          <MetricPill
                            label="SPR"
                            value={liveAdvice.spr.toFixed(1)}
                            color="var(--casino-info)"
                          />
                          {liveAdvice.outsCount > 0 && (
                            <MetricPill
                              label="OUTS"
                              value={`${liveAdvice.outsCount}`}
                              color="rgb(184, 112, 240)"
                            />
                          )}
                          <div className="flex-1" />
                          {!isPreviewAdvice && isHeroTurn && (
                            <button
                              onClick={() => onPerformAction(liveAdvice.recommendedAction)}
                              className="flex items-center gap-1 rounded-full px-2.5 py-1 text-[10.5px] font-bold text-black active:scale-95"
                              style={{ background: accent }}
                            >
                              <Check size={11} />
                              <span>Đánh theo</span>
                            </button>
                          )}
                        </div>
                      </div>
                    );
                  })()}

                  {/* 2. Deep AI Insight Card */}
                  <div
                    className="space-y-2 rounded-[10px] bg-[var(--casino-surface-elevated)] p-2.5"
                    style={{ border: '1px solid color-mix(in srgb, var(--casino-gold) 35%, transparent)' }}
                  >
                    <div className="flex items-center gap-1.5">
                      <Sparkles size={12} className="text-[var(--casino-gold)]" />
                      <span className="font-mono-num text-[11px] font-bold text-[var(--casino-gold)]">
                        AI Coach · {deepSource}
                      </span>
                      <div className="flex-1" />
                      <button
                        onClick={handleDeepAnalyze}
                        disabled={loadingDeep}
                        className="rounded-full px-2.5 py-0.5 text-[10.5px] font-bold text-[var(--casino-gold)] transition active:scale-95"
                        style={{
                          background: 'var(--casino-gold-soft)',
                          border: '0.8px solid color-mix(in srgb, var(--casino-gold) 45%, transparent)',
                        }}
                      >
                        {loadingDeep
                          ? 'Đang gọi...'
                          : deepInsight
                            ? l10n.reanalyzeGemini
                            : l10n.askGeminiNow}
                      </button>
                    </div>
                    {deepInsight ? (
                      <StreamingAIText fullText={deepInsight} isGenerating={loadingDeep} />
                    ) : (
                      <p className="text-[10.5px] text-[var(--casino-text-secondary)]">
                        Nhấn &quot;{l10n.askGeminiNow}&quot; để nhận gợi ý ngắn gọn không Markdown theo thế bài hiện tại.
                      </p>
                    )}
                  </div>

                  {/* 3. EV Options Table */}
                  <div className="space-y-1.5 rounded-[10px] border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] p-2.5">
                    <div className="text-[11px] font-bold text-[var(--casino-gold)]">
                      {l10n.coachStep5EVTitle}
                    </div>
                    {liveAdvice.evOptions.map((opt) => (
                      <div
                        key={opt.id}
                        className="flex items-center justify-between rounded-md px-2 py-1"
                        style={{
                          background: opt.isRecommended
                            ? 'color-mix(in srgb, var(--casino-emerald) 14%, transparent)'
                            : 'var(--casino-input-bg)',
                          border: opt.isRecommended
                            ? '1px solid color-mix(in srgb, var(--casino-emerald) 45%, transparent)'
                            : '1px solid transparent',
                        }}
                      >
                        <div className="flex items-center gap-1.5 text-[11px]">
                          {opt.isRecommended ? (
                            <CheckCircle2 size={11} className="text-[var(--casino-emerald)]" />
                          ) : (
                            <Circle size={11} className="text-[var(--casino-text-muted)]" />
                          )}
                          <span className={opt.isRecommended ? 'font-bold' : ''}>{opt.label}</span>
                        </div>
                        <span
                          className="font-mono-num text-[10.5px] font-bold"
                          style={{
                            color:
                              opt.evChips >= 0 ? 'var(--casino-emerald)' : 'var(--casino-danger)',
                          }}
                        >
                          {PokerCurrency.formatBbValue(opt.evBb, true)} (
                          {PokerCurrency.formatChips(opt.evChips, true)})
                        </span>
                      </div>
                    ))}
                  </div>

                  {/* 4. Collapsible Steps 1-4 */}
                  <div className="rounded-[10px] border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] p-2.5">
                    <button
                      onClick={() => setShowDetailedSteps((s) => !s)}
                      className="flex w-full items-center justify-between text-[11px] font-semibold text-[var(--casino-text-secondary)]"
                    >
                      <span className="flex items-center gap-1.5">
                        <ListOrdered size={12} />
                        Chi tiết 5 bước (Vị trí · Bài · Toán · Đối thủ)
                      </span>
                      {showDetailedSteps ? <ChevronUp size={13} /> : <ChevronDown size={13} />}
                    </button>
                    {showDetailedSteps && (
                      <div className="mt-2 space-y-1.5">
                        <StepCard num="1" title={l10n.coachStep1Title} body={liveAdvice.step1PositionContext} accent="var(--casino-info)" />
                        <StepCard num="2" title={l10n.coachStep2Title} body={liveAdvice.step2HandAndBoard} accent="var(--casino-emerald)" />
                        <StepCard num="3" title={l10n.coachStep3Title} body={liveAdvice.step3MathAndOdds} accent="var(--casino-gold)" />
                        <StepCard num="4" title={l10n.coachStep4Title} body={liveAdvice.step4OpponentReads} accent="rgb(184, 112, 240)" />
                      </div>
                    )}
                  </div>
                </>
              )
            ) : (
              <div className="space-y-1.5 rounded-[10px] border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] p-3">
                <div className="flex items-center gap-1.5 text-[12.5px] font-bold">
                  <Brain size={14} className="text-[var(--casino-gold)]" />
                  <span>{state.isHandFinished ? l10n.handFinished : 'Đang quan sát bàn đấu'}</span>
                </div>
                <p className="text-[11px] text-[var(--casino-text-secondary)]">
                  {state.isHandFinished && state.handSummaryInsight
                    ? state.handSummaryInsight
                    : 'Gợi ý hành động tối ưu, Equity & phân tích AI tự động xuất hiện ngay khi tới lượt hoặc khi bạn đang trong ván.'}
                </p>
              </div>
            )}

            {/* Q&A Section */}
            <div className="space-y-1.5 pt-1">
              <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--casino-text-secondary)]">
                <span>Hỏi đáp nhanh với AI</span>
                {isAsking && <Loader2 size={11} className="animate-spin text-[var(--casino-gold)]" />}
              </div>
              {qaMessages.map((m) => (
                <div key={m.id} className={`flex ${m.isUser ? 'justify-end' : 'justify-start'}`}>
                  {m.isUser ? (
                    <div
                      className="max-w-[85%] rounded-[9px] px-2.5 py-1.5 text-[11px] font-medium text-black"
                      style={{ background: 'var(--casino-gold)' }}
                    >
                      {m.text}
                    </div>
                  ) : (
                    <div className="max-w-[92%] rounded-[9px] border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1.5">
                      <StreamingAIText fullText={m.text} fontSize={11} />
                    </div>
                  )}
                </div>
              ))}
            </div>
          </div>

          {/* Chat Footer */}
          <div className="space-y-1.5 p-2.5" style={{ borderTop: '1px solid var(--casino-border)' }}>
            <div className="flex gap-1.5 overflow-x-auto pb-0.5">
              {QUICK_TOPICS.map((topic) => (
                <button
                  key={topic}
                  onClick={() => handleAskQuestion(topic)}
                  className="shrink-0 rounded-full border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1 text-[10.5px] font-semibold text-[var(--casino-gold)] transition active:scale-95"
                >
                  {topic}
                </button>
              ))}
            </div>
            <form
              onSubmit={(e) => {
                e.preventDefault();
                void handleAskQuestion(chatInput);
              }}
              className="flex items-center gap-1.5"
            >
              <input
                value={chatInput}
                onChange={(e) => setChatInput(e.target.value)}
                placeholder={l10n.chatPlaceholder}
                className="flex-1 rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 text-[12px] text-[var(--casino-text)] outline-none focus:border-[var(--casino-gold)]"
              />
              <button
                type="submit"
                disabled={!chatInput.trim() || isAsking}
                className="flex h-8 w-8 items-center justify-center rounded-lg text-black disabled:opacity-45"
                style={{ background: 'var(--casino-gold)' }}
              >
                <Send size={13} />
              </button>
            </form>
          </div>
        </div>
      )}

      {/* TAB 2: 13x13 Preflop Range Matrix */}
      {aiSupportEnabled && effectiveTab === 'range' && (
        <div className="flex-1 space-y-2.5 overflow-y-auto p-3">
          <div className="text-[13px] font-bold text-[var(--casino-gold)]">
            Bảng Range Preflop — Bàn {config.tableSize} người
          </div>
          <div className="flex gap-1 overflow-x-auto pb-1">
            {RFI_POSITIONS[config.tableSize].map((pos) => (
              <button
                key={pos}
                onClick={() => setRangePos(pos)}
                className="rounded-full px-2.5 py-1 text-[11px] font-bold transition"
                style={{
                  background: rangePos === pos ? 'var(--casino-gold)' : 'var(--casino-surface-elevated)',
                  color: rangePos === pos ? '#000' : 'var(--casino-text-secondary)',
                }}
              >
                {pos}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between text-[11px]">
            <span className="text-[var(--casino-text-secondary)]">Vị trí: {rangePos}</span>
            <span className="font-mono-num font-bold text-[var(--casino-emerald)]">
              Mở ~
              {Math.round(
                (rangeCells.filter((c) => c.action !== 'fold').length / 169) * 100
              )}
              %
            </span>
          </div>

          <div className="grid grid-cols-13 gap-[2px] rounded-[10px] bg-[var(--casino-surface-elevated)] p-1.5">
            {rangeCells.map((cell) => {
              const isHero = cell.code === heroCanonCode;
              const bg =
                cell.action === 'raise'
                  ? 'rgb(199, 61, 66)'
                  : cell.action === 'mixed'
                    ? 'rgb(194, 138, 41)'
                    : cell.action === 'call'
                      ? 'rgb(41, 138, 97)'
                      : 'rgb(41, 41, 41)';
              return (
                <div
                  key={cell.code}
                  title={`${cell.code} (${Math.round(cell.powerScore)}/100)`}
                  className="font-mono-num flex h-[23px] items-center justify-center rounded-[3px] text-[8px] font-semibold"
                  style={{
                    background: bg,
                    color: cell.action === 'fold' ? 'rgba(255,255,255,0.45)' : '#FFFFFF',
                    outline: isHero ? '2px solid var(--casino-gold)' : 'none',
                    zIndex: isHero ? 2 : 0,
                  }}
                >
                  {cell.code}
                </div>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center gap-3 text-[10px] text-[var(--casino-text-secondary)]">
            <LegendSwatch color="rgb(199, 61, 66)" label="Raise/Mở" />
            <LegendSwatch color="rgb(194, 138, 41)" label="Trộn" />
            <LegendSwatch color="rgb(41, 138, 97)" label="Call/Limp" />
            <LegendSwatch color="rgb(41, 41, 41)" label="Fold" />
          </div>

          {heroCanonCode && (
            <div
              className="flex items-center gap-2 rounded-lg p-2 text-[11.5px] font-semibold"
              style={{ background: 'var(--casino-gold-soft)' }}
            >
              <Hand size={13} className="text-[var(--casino-gold)]" />
              <span>
                Bài hiện tại: {heroCanonCode} →{' '}
                {rangeCells.find((c) => c.code === heroCanonCode)?.action.toUpperCase() ?? 'FOLD'} ở{' '}
                {rangePos}
              </span>
            </div>
          )}
        </div>
      )}

      {/* TAB 3: Hand History */}
      {effectiveTab === 'history' && (
        <div className="flex-1 space-y-2 overflow-y-auto p-3">
          {handHistory.length === 0 ? (
            <div className="flex h-full flex-col items-center justify-center gap-2 text-center">
              <Clock size={28} className="text-[var(--casino-text-muted)]" />
              <div className="text-[13px] font-semibold text-[var(--casino-text-secondary)]">
                {l10n.noHandHistoryTitle}
              </div>
              <p className="max-w-[260px] text-[11.5px] text-[var(--casino-text-muted)]">
                Sau khi hoàn thành mỗi ván, hệ thống tự động lưu diễn biến, bài đối thủ, điểm chấm EV &amp; mã SHA-256 Provably Fair.
              </p>
            </div>
          ) : (
            handHistory.map((rec) => {
              const expanded = expandedHandId === rec.id;
              const worst = rec.heroGrades.reduce(
                (acc, g) => (!acc || g.evLossBb > acc.evLossBb ? g : acc),
                null as (typeof rec.heroGrades)[0] | null
              );
              return (
                <div
                  key={rec.id}
                  className="rounded-[10px] border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] p-2.5"
                >
                  <button
                    onClick={() => setExpandedHandId(expanded ? null : rec.id)}
                    className="flex w-full items-center justify-between text-left"
                  >
                    <div>
                      <div className="flex items-center gap-1.5">
                        <span className="text-[12px] font-bold text-[var(--casino-gold)]">
                          Ván #{rec.handNumber}
                        </span>
                        <span className="rounded-full bg-[var(--casino-surface)] px-1.5 py-0.5 text-[9.5px] font-bold">
                          {rec.heroPosition}
                        </span>
                        <span className="font-mono-num text-[11.5px] font-bold">
                          {rec.heroCards.map(cardShortName).join(' ')}
                        </span>
                      </div>
                      <div className="font-mono-num text-[10.5px] text-[var(--casino-text-secondary)]">
                        {rec.communityCards.length > 0
                          ? `Board: ${rec.communityCards.map(cardShortName).join(' ')}`
                          : 'Kết thúc tại Preflop'}
                      </div>
                    </div>
                    <div className="text-right">
                      <div
                        className="font-mono-num text-[11px] font-bold"
                        style={{
                          color:
                            rec.heroNetChips > 0
                              ? 'var(--casino-emerald)'
                              : rec.heroNetChips < 0
                                ? 'var(--casino-danger)'
                                : 'var(--casino-text-secondary)',
                        }}
                      >
                        {PokerCurrency.formatChipsAndBuyIns(rec.heroNetChips, true)}
                      </div>
                      {worst && (
                        <span
                          className="rounded-full px-1.5 py-0.5 text-[9px] font-bold"
                          style={{
                            background: `color-mix(in srgb, ${gradeColor(worst.rating)} 22%, transparent)`,
                            color: gradeColor(worst.rating),
                          }}
                        >
                          {gradeBadgeText(worst.rating)}
                        </span>
                      )}
                    </div>
                  </button>

                  {expanded && (
                    <div className="mt-2 space-y-2 border-t border-[var(--casino-border)] pt-2">
                      {aiSupportEnabled && (
                        <div className="flex gap-1.5">
                          <button
                            onClick={() => onOpenHandReview(rec.id)}
                            className="flex items-center gap-1 rounded-md px-2 py-1 text-[10.5px] font-bold text-black"
                            style={{ background: 'var(--casino-gold)' }}
                          >
                            <FileSearch size={11} /> AI Review chi tiết
                          </button>
                          <button
                            onClick={async () => {
                              const rep = await api.reviewHand(rec);
                              onLaunchScenario(rep.replayScenario);
                            }}
                            className="flex items-center gap-1 rounded-md border border-[var(--casino-border)] px-2 py-1 text-[10.5px] font-semibold"
                          >
                            <RotateCcw size={11} /> Luyện lại
                          </button>
                        </div>
                      )}
                      <div className="text-[11px] font-semibold text-[var(--casino-gold)]">
                        {rec.summaryInsight}
                      </div>
                      {rec.deckReveal && (
                        <div className="flex items-center gap-1 font-mono-num text-[9.5px] text-emerald-400">
                          <ShieldCheck size={11} />
                          SHA-256: {rec.deckReveal.commitmentSha256.slice(0, 18)}…
                        </div>
                      )}
                      {rec.revealedHands.length > 0 && (
                        <div className="space-y-0.5 text-[10.5px]">
                          <div className="font-bold">Bài đối thủ:</div>
                          {rec.revealedHands.map((opp) => (
                            <div key={opp.seatIndex} className="font-mono-num text-[var(--casino-text-secondary)]">
                              • {opp.playerName} ({opp.position}):{' '}
                              {opp.holeCards.map(cardShortName).join(' ')} — {opp.handDescription}
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  )}
                </div>
              );
            })
          )}
        </div>
      )}

      {/* TAB 4: Session Ledger & Bankroll Curve */}
      {effectiveTab === 'ledger' && (
        <div className="flex-1 space-y-3 overflow-y-auto p-3">
          <div className="grid grid-cols-3 gap-2">
            <KpiCard
              title="Lợi nhuận"
              value={PokerCurrency.formatChips(netChips, true)}
              sub={PokerCurrency.formatBuyIns(netChips, true)}
              color={netChips >= 0 ? 'var(--casino-emerald)' : 'var(--casino-danger)'}
            />
            <KpiCard
              title="Chuẩn AI"
              value={`${
                stats.decisionGrades.length > 0
                  ? Math.round(
                      (stats.decisionGrades.filter(
                        (g) => g.rating === 'optimal' || g.rating === 'good'
                      ).length /
                        stats.decisionGrades.length) *
                        100
                    )
                  : 0
              }%`}
              sub={`${stats.decisionGrades.length} quyết định`}
              color="var(--casino-gold)"
            />
            <KpiCard
              title="Winrate"
              value={`${
                stats.heroHud.handsPlayed > 0
                  ? Math.round((stats.heroHud.handsWon / stats.heroHud.handsPlayed) * 100)
                  : 0
              }%`}
              sub={`${stats.totalHands} ván`}
              color="var(--casino-info)"
            />
          </div>

          {/* Bankroll Curve SVG */}
          <div className="space-y-1">
            <div className="text-[12px] font-bold text-[var(--casino-gold)]">
              Biểu Đồ Chip Qua Các Ván
            </div>
            <div className="h-[110px] rounded-[10px] bg-[var(--casino-input-bg)] p-2">
              <BankrollSvg points={stats.bankrollHistory} />
            </div>
          </div>

          {/* Table Standings */}
          <div className="space-y-1">
            <div className="text-[12px] font-bold text-[var(--casino-gold)]">
              Stack &amp; Buy-In Trên Bàn (1 BI = $1,000)
            </div>
            <div className="space-y-1">
              {state.players.map((p) => {
                const net = p.chips - p.totalBuyInChips;
                return (
                  <div
                    key={p.seatIndex}
                    className="flex items-center justify-between rounded-md px-2 py-1 text-[10.5px]"
                    style={{
                      background: p.isHero
                        ? 'var(--casino-gold-soft)'
                        : 'var(--casino-surface-elevated)',
                    }}
                  >
                    <span
                      className={`truncate ${p.isHero ? 'font-bold text-[var(--casino-gold)]' : 'font-medium'}`}
                    >
                      {p.name}
                    </span>
                    <div className="flex items-center gap-3 font-mono-num">
                      <span>{PokerCurrency.formatChips(p.chips)}</span>
                      <span
                        className="w-[54px] text-right font-bold"
                        style={{
                          color:
                            net > 0
                              ? 'var(--casino-emerald)'
                              : net < 0
                                ? 'var(--casino-danger)'
                                : 'var(--casino-text-secondary)',
                        }}
                      >
                        {PokerCurrency.formatBuyIns(net, true)}
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}
    </aside>
  );
};

const MetricPill: React.FC<{ label: string; value: string; color: string }> = ({
  label,
  value,
  color,
}) => (
  <div className="rounded-md bg-[var(--casino-surface)] px-2 py-0.5 leading-tight">
    <div className="text-[8px] font-bold text-[var(--casino-text-muted)]">{label}</div>
    <div className="font-mono-num text-[11px] font-extrabold" style={{ color }}>
      {value}
    </div>
  </div>
);

const StepCard: React.FC<{ num: string; title: string; body: string; accent: string }> = ({
  num,
  title,
  body,
  accent,
}) => (
  <div className="space-y-1 rounded-[7px] bg-[var(--casino-input-bg)] p-2">
    <div className="flex items-center gap-1.5">
      <span
        className="flex h-4 w-4 items-center justify-center rounded-full text-[9px] font-black"
        style={{
          background: `color-mix(in srgb, ${accent} 24%, transparent)`,
          color: accent,
        }}
      >
        {num}
      </span>
      <span className="text-[11px] font-bold">{title}</span>
    </div>
    <p className="whitespace-pre-line text-[10.5px] leading-relaxed text-[var(--casino-text-secondary)]">
      {body}
    </p>
  </div>
);

const LegendSwatch: React.FC<{ color: string; label: string }> = ({ color, label }) => (
  <span className="flex items-center gap-1">
    <span className="h-2.5 w-2.5 rounded-[2px]" style={{ background: color }} />
    {label}
  </span>
);

const KpiCard: React.FC<{ title: string; value: string; sub: string; color: string }> = ({
  title,
  value,
  sub,
  color,
}) => (
  <div className="rounded-lg bg-[var(--casino-surface-elevated)] p-2">
    <div className="text-[9.5px] text-[var(--casino-text-muted)]">{title}</div>
    <div className="font-mono-num text-[14px] font-extrabold" style={{ color }}>
      {value}
    </div>
    <div className="font-mono-num truncate text-[9px] text-[var(--casino-text-secondary)]">
      {sub}
    </div>
  </div>
);

const BankrollSvg: React.FC<{ points: Array<{ handNumber: number; cumulativeNetChips: number }> }> = ({
  points,
}) => {
  const vals = points.map((p) => p.cumulativeNetChips);
  const minVal = Math.min(0, ...vals);
  const maxVal = Math.max(1000, ...vals);
  const span = Math.max(50, maxVal - minVal);
  const w = 320;
  const h = 92;
  const zeroY = h - ((0 - minVal) / span) * h;

  const polyline =
    points.length >= 2
      ? points
          .map((pt, i) => {
            const x = (i / Math.max(1, points.length - 1)) * w;
            const y = h - ((pt.cumulativeNetChips - minVal) / span) * h;
            return `${x.toFixed(1)},${y.toFixed(1)}`;
          })
          .join(' ')
      : '';

  const positive = (points[points.length - 1]?.cumulativeNetChips ?? 0) >= 0;

  return (
    <svg viewBox={`0 0 ${w} ${h}`} className="h-full w-full">
      <line
        x1={0}
        y1={zeroY}
        x2={w}
        y2={zeroY}
        stroke="var(--casino-border)"
        strokeWidth="1"
        strokeDasharray="4 4"
      />
      {polyline && (
        <polyline
          fill="none"
          stroke={positive ? 'var(--casino-emerald)' : 'var(--casino-danger)'}
          strokeWidth="2.2"
          strokeLinecap="round"
          strokeLinejoin="round"
          points={polyline}
        />
      )}
    </svg>
  );
};
