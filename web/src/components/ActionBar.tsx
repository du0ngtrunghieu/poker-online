import React, { useEffect, useMemo } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import {
  Banknote,
  CheckSquare,
  FastForward,
  FileSearch,
  Lightbulb,
  Loader2,
  Minus,
  Play,
  Plus,
  PlusCircle,
  Sparkles,
  Square,
} from 'lucide-react';
import type {
  CoachAdvice,
  DecisionGrade,
  GameConfig,
  GameState,
  LegalActions,
  PlayerAction,
  PreAction,
} from '../types/poker';
import { actionShortLabel, getL10n, PokerCurrency } from '../i18n/localization';
import { gradeBadgeText, gradeColor } from '../theme/casinoTheme';

interface ActionBarProps {
  state: GameState;
  config: GameConfig;
  aiSupportEnabled: boolean;
  viewerSeatIndex: number | null;
  legalActions: LegalActions | null;
  projectedLegalActions: LegalActions | null;
  liveAdvice: CoachAdvice | null;
  isPreviewAdvice: boolean;
  examHintRevealed: boolean;
  lastDecisionGrade: DecisionGrade | null;
  raiseAmount: number;
  onChangeRaiseAmount: (val: number) => void;
  pendingPreAction: PreAction | null;
  onTogglePreAction: (pa: PreAction) => void;
  preActionRaiseAmount: number;
  onAdjustPreActionRaise: (delta: number) => void;
  isFastForwarding: boolean;
  autoNextHandMs: number | null;
  hasLatestHand: boolean;
  onPerformAction: (action: PlayerAction) => void;
  onNextHand: () => void;
  onRebuy: (topUpOnly?: boolean) => void;
  onFastForward: () => void;
  onOpenLatestReview: () => void;
}

export function computeQuickBetPresets(
  state: GameState,
  legal: LegalActions
): Array<{ label: string; amount: number }> {
  if (!legal.canBet && !legal.canRaise) return [];
  const pot = Math.max(state.bigBlind, state.committedPot + state.players.reduce((a, p) => a + p.currentStreetBet, 0));
  const round5 = (n: number) => Math.max(5, Math.round(n / 5) * 5);
  const clamp = (n: number) => Math.max(legal.minBetOrRaiseTo, Math.min(legal.maxBetOrRaiseTo, n));

  const raw =
    state.street === 'preflop'
      ? [
          { label: '2.5x', amount: round5(state.bigBlind * 2.5) },
          { label: '3x', amount: round5(state.bigBlind * 3) },
          { label: '4x', amount: round5(state.bigBlind * 4) },
          { label: 'Pot', amount: round5(pot + legal.callAmount) },
          { label: 'All-in', amount: legal.maxBetOrRaiseTo },
        ]
      : [
          { label: '1/3', amount: round5(pot / 3 + state.currentStreetBet) },
          { label: '1/2', amount: round5(pot / 2 + state.currentStreetBet) },
          { label: '2/3', amount: round5((pot * 2) / 3 + state.currentStreetBet) },
          { label: 'Pot', amount: round5(pot + state.currentStreetBet) },
          { label: 'All-in', amount: legal.maxBetOrRaiseTo },
        ];
  return raw.map((p) => ({ label: p.label, amount: clamp(p.amount) }));
}

export const ActionBar: React.FC<ActionBarProps> = ({
  state,
  config,
  aiSupportEnabled,
  viewerSeatIndex,
  legalActions,
  projectedLegalActions,
  liveAdvice,
  examHintRevealed,
  lastDecisionGrade,
  raiseAmount,
  onChangeRaiseAmount,
  pendingPreAction,
  onTogglePreAction,
  preActionRaiseAmount,
  onAdjustPreActionRaise,
  isFastForwarding,
  autoNextHandMs,
  hasLatestHand,
  onPerformAction,
  onNextHand,
  onRebuy,
  onFastForward,
  onOpenLatestReview,
}) => {
  const l10n = getL10n(config.language);
  const localPlayer =
    viewerSeatIndex !== null
      ? (state.players.find((p) => p.seatIndex === viewerSeatIndex) ?? null)
      : null;
  const isHeroTurn =
    !state.isHandFinished &&
    viewerSeatIndex !== null &&
    state.currentActorSeatIndex === viewerSeatIndex &&
    legalActions !== null;

  const canIncrease = Boolean(legalActions && (legalActions.canBet || legalActions.canRaise));
  const presets = useMemo(
    () => (legalActions ? computeQuickBetPresets(state, legalActions) : []),
    [state, legalActions]
  );

  // Clamp raiseAmount when legal bounds change
  useEffect(() => {
    if (!legalActions || !canIncrease) return;
    if (raiseAmount < legalActions.minBetOrRaiseTo || raiseAmount > legalActions.maxBetOrRaiseTo) {
      const defVal = presets[1]?.amount ?? legalActions.minBetOrRaiseTo;
      onChangeRaiseAmount(
        Math.max(legalActions.minBetOrRaiseTo, Math.min(legalActions.maxBetOrRaiseTo, defVal))
      );
    }
  }, [legalActions, canIncrease, presets, raiseAmount, onChangeRaiseAmount]);

  const showHints = aiSupportEnabled && (config.coachMode === 'guidedLive' || examHintRevealed);
  const recAction = showHints ? liveAdvice?.recommendedAction ?? null : null;

  const heroChips = localPlayer?.chips ?? 0;
  const needsRebuy = localPlayer !== null && heroChips < state.bigBlind;
  const heroCanPreAct =
    localPlayer !== null &&
    !state.isHandFinished &&
    !isHeroTurn &&
    !localPlayer.isFolded &&
    !localPlayer.isAllIn &&
    !localPlayer.isSittingOut;

  const allHumansInactive = state.players
    .filter((p) => p.isHuman)
    .every((p) => p.isFolded || p.isAllIn || p.isSittingOut);
  const canFastForward = !state.isHandFinished && allHumansInactive && !isFastForwarding;

  const heroToCallWhileWaiting = localPlayer
    ? Math.max(0, Math.min(localPlayer.chips, state.currentStreetBet - localPlayer.currentStreetBet))
    : 0;

  const actorName =
    state.currentActorSeatIndex !== null
      ? state.players.find((p) => p.seatIndex === state.currentActorSeatIndex)?.name ?? '...'
      : '...';

  const autoDealSec =
    autoNextHandMs !== null ? Math.max(0, Math.ceil((autoNextHandMs - Date.now()) / 1000)) : null;

  const isRecMatch = (kind: 'fold' | 'check' | 'call' | 'betRaise' | 'allIn'): boolean => {
    if (!recAction) return false;
    if (kind === 'fold') return recAction.type === 'fold';
    if (kind === 'check') return recAction.type === 'check';
    if (kind === 'call') return recAction.type === 'call';
    if (kind === 'betRaise') return recAction.type === 'bet' || recAction.type === 'raise';
    return recAction.type === 'allIn';
  };

  return (
    <div
      className="flex flex-col gap-2 px-3.5 py-2.5"
      style={{
        background: 'var(--casino-surface)',
        borderTop: '1px solid var(--casino-border)',
      }}
    >
      {/* Instant Post-Action GTO Decision Grade Banner (Solo Practice only) */}
      <AnimatePresence>
        {aiSupportEnabled && lastDecisionGrade && (
          <motion.div
            key={lastDecisionGrade.id}
            initial={{ y: 8, opacity: 0 }}
            animate={{ y: 0, opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ type: 'spring', stiffness: 320, damping: 26 }}
            className="flex items-center gap-2 rounded-lg px-2.5 py-1.5"
            style={{
              background: `color-mix(in srgb, ${gradeColor(lastDecisionGrade.rating)} 14%, transparent)`,
              border: `1px solid color-mix(in srgb, ${gradeColor(lastDecisionGrade.rating)} 42%, transparent)`,
            }}
          >
            <span
              className="shrink-0 rounded-full px-2 py-0.5 text-[10.5px] font-extrabold text-black"
              style={{ background: gradeColor(lastDecisionGrade.rating) }}
            >
              {gradeBadgeText(lastDecisionGrade.rating)}
            </span>
            <span className="line-clamp-2 text-[11.5px] font-medium text-[var(--casino-text)]">
              {lastDecisionGrade.feedbackVietnamese}
            </span>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Main Action Area */}
      {state.isHandFinished ? (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="min-w-0">
            <div className="text-[12.5px] font-bold text-[var(--casino-gold)]">
              {l10n.handLabel(state.handNumber)} {l10n.handFinished}
            </div>
            <div className="truncate text-[11.5px] text-[var(--casino-text-secondary)]">
              {state.handSummaryInsight || 'Sẵn sàng chia ván mới.'}
            </div>
          </div>

          <div className="flex items-center gap-2">
            {aiSupportEnabled && hasLatestHand && (
              <button
                onClick={onOpenLatestReview}
                className="flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11.5px] font-semibold transition active:scale-95"
                style={{
                  borderColor: 'color-mix(in srgb, var(--casino-info) 50%, transparent)',
                  color: 'var(--casino-info)',
                  background: 'color-mix(in srgb, var(--casino-info) 12%, transparent)',
                }}
              >
                <FileSearch size={13} />
                <span>AI Review ván này</span>
              </button>
            )}

            {localPlayer && heroChips < PokerCurrency.buyInChips && !needsRebuy && (
              <button
                onClick={() => onRebuy(true)}
                className="flex items-center gap-1 rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1.5 text-[11.5px] font-semibold text-[var(--casino-text)] transition hover:opacity-90 active:scale-95"
              >
                <PlusCircle size={13} />
                <span>{l10n.topUpLabel}</span>
              </button>
            )}

            {needsRebuy ? (
              <button
                onClick={() => onRebuy(false)}
                className="flex items-center gap-1.5 rounded-lg px-3.5 py-2 text-[12.5px] font-bold text-black shadow transition active:scale-95"
                style={{ background: 'var(--casino-gold)' }}
              >
                <Banknote size={14} />
                <span>{l10n.rebuyButton}</span>
              </button>
            ) : (
              <button
                onClick={onNextHand}
                className="flex items-center gap-1.5 rounded-lg px-4 py-2 text-[12.5px] font-bold text-black shadow transition active:scale-95"
                style={{ background: 'var(--casino-emerald)' }}
              >
                <Play size={13} fill="currentColor" />
                <span>
                  {l10n.nextHandButton} (Space)
                  {autoDealSec !== null && autoDealSec > 0 ? ` · ${autoDealSec}s` : ''}
                </span>
              </button>
            )}
          </div>
        </div>
      ) : isHeroTurn && legalActions ? (
        <div className="flex flex-col gap-2">
          {/* Bet/Raise Sizing Presets & Slider */}
          {canIncrease && (
            <div className="flex flex-wrap items-center gap-1.5">
              <span className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                {l10n.chooseSizingLabel(legalActions.canBet)}
              </span>

              {presets.map((preset, idx) => {
                const active = Math.abs(raiseAmount - preset.amount) <= 2;
                return (
                  <button
                    key={preset.label}
                    onClick={() => onChangeRaiseAmount(preset.amount)}
                    className="flex items-center gap-1 rounded-[7px] px-2.5 py-1.5 text-[11.5px] font-bold transition active:scale-95"
                    style={{
                      background: active
                        ? 'color-mix(in srgb, var(--casino-gold) 28%, transparent)'
                        : 'var(--casino-surface-elevated)',
                      color: 'var(--casino-gold)',
                    }}
                  >
                    <span className="font-mono-num text-[9px] opacity-65">[{idx + 1}]</span>
                    <span>{preset.label}</span>
                  </button>
                );
              })}

              {legalActions.maxBetOrRaiseTo > legalActions.minBetOrRaiseTo ? (
                <div className="flex flex-1 items-center gap-1.5 min-w-[160px]">
                  <button
                    onClick={() =>
                      onChangeRaiseAmount(
                        Math.max(legalActions.minBetOrRaiseTo, raiseAmount - 5)
                      )
                    }
                    className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-[var(--casino-surface-elevated)] text-[var(--casino-text)] active:scale-95"
                  >
                    <Minus size={12} />
                  </button>
                  <input
                    type="range"
                    className="gold-slider flex-1"
                    min={legalActions.minBetOrRaiseTo}
                    max={legalActions.maxBetOrRaiseTo}
                    step={5}
                    value={raiseAmount}
                    onChange={(e) => onChangeRaiseAmount(Number(e.target.value))}
                  />
                  <button
                    onClick={() =>
                      onChangeRaiseAmount(
                        Math.min(legalActions.maxBetOrRaiseTo, raiseAmount + 5)
                      )
                    }
                    className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-[var(--casino-surface-elevated)] text-[var(--casino-text)] active:scale-95"
                  >
                    <Plus size={12} />
                  </button>
                </div>
              ) : (
                <div className="flex-1" />
              )}

              <div className="min-w-[92px] text-right leading-tight">
                <div className="font-mono-num text-[12px] font-bold text-[var(--casino-text)]">
                  {PokerCurrency.formatChips(raiseAmount)}
                </div>
                <div className="font-mono-num text-[10px] font-semibold text-[var(--casino-gold)]">
                  {PokerCurrency.formatBb(raiseAmount)}
                </div>
              </div>
            </div>
          )}

          {/* Primary Action Buttons */}
          <div className="flex flex-wrap items-center gap-2">
            {legalActions.canFold && (
              <ActionButton
                title={l10n.foldActionTitle}
                subtitle={l10n.foldSubtitle}
                color="rgb(115, 56, 61)"
                isRecommended={isRecMatch('fold')}
                onClick={() => onPerformAction({ type: 'fold' })}
              />
            )}

            {legalActions.canCheck ? (
              <ActionButton
                title={l10n.checkActionTitle}
                subtitle="$0"
                color="rgb(54, 148, 224)"
                isRecommended={isRecMatch('check')}
                onClick={() => onPerformAction({ type: 'check' })}
              />
            ) : legalActions.callAmount > 0 ? (
              <ActionButton
                title={l10n.callActionTitle}
                subtitle={`${PokerCurrency.formatChips(legalActions.callAmount)} · ${PokerCurrency.formatBb(legalActions.callAmount)}`}
                color="rgb(41, 184, 114)"
                isRecommended={isRecMatch('call')}
                onClick={() => onPerformAction({ type: 'call' })}
              />
            ) : null}

            {canIncrease && (
              <>
                {(() => {
                  const isAllInAmt = raiseAmount >= legalActions.maxBetOrRaiseTo;
                  return (
                    <ActionButton
                      title={l10n.betRaiseLabel(isAllInAmt, legalActions.canBet)}
                      subtitle={`${PokerCurrency.formatChips(raiseAmount)} · ${PokerCurrency.formatBb(raiseAmount)}`}
                      color={isAllInAmt ? 'rgb(224, 68, 72)' : 'rgb(219, 143, 36)'}
                      isRecommended={isAllInAmt ? isRecMatch('allIn') : isRecMatch('betRaise')}
                      onClick={() =>
                        onPerformAction(
                          legalActions.canBet
                            ? { type: 'bet', amount: raiseAmount }
                            : { type: 'raise', amount: raiseAmount }
                        )
                      }
                    />
                  );
                })()}

                {raiseAmount < legalActions.maxBetOrRaiseTo && (
                  <ActionButton
                    title="All-in [A]"
                    subtitle={`${PokerCurrency.formatChips(legalActions.maxBetOrRaiseTo)} · ${PokerCurrency.formatBuyIns(legalActions.maxBetOrRaiseTo)}`}
                    color="rgb(214, 58, 64)"
                    isRecommended={isRecMatch('allIn')}
                    onClick={() => onPerformAction({ type: 'allIn' })}
                  />
                )}
              </>
            )}

            <div className="flex-1" />

            {liveAdvice && showHints && (
              <button
                onClick={() => onPerformAction(liveAdvice.recommendedAction)}
                className="flex items-center gap-1.5 rounded-[9px] px-3.5 py-2 text-left transition active:scale-95"
                style={{
                  background: 'color-mix(in srgb, var(--casino-gold) 18%, transparent)',
                  color: 'var(--casino-gold)',
                  border: '1px solid color-mix(in srgb, var(--casino-gold) 65%, transparent)',
                }}
              >
                <Sparkles size={14} />
                <div className="leading-tight">
                  <div className="text-[11px] font-bold">{l10n.followAIButton}</div>
                  <div className="font-mono-num text-[10px]">
                    {actionShortLabel(liveAdvice.recommendedAction, legalActions.callAmount)}
                  </div>
                </div>
              </button>
            )}
          </div>
        </div>
      ) : (
        /* Waiting for Other Players / Bots Bar with Pre-Action Queue */
        <div className="flex flex-col gap-1.5 py-0.5">
          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center gap-1.5 text-[12px] font-medium text-[var(--casino-text-secondary)]">
              <Loader2 size={13} className="animate-spin text-[var(--casino-gold)]" />
              <span>
                {state.isRunoutPending
                  ? l10n.runningOutCards
                  : `${l10n.waitingPrefix} ${actorName}`}
              </span>
            </div>

            {liveAdvice && showHints && heroCanPreAct && (
              <span
                className="font-mono-num flex items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] font-bold"
                style={{
                  background: 'color-mix(in srgb, var(--casino-info) 18%, transparent)',
                  color: 'var(--casino-info)',
                }}
              >
                <Lightbulb size={10} />
                Dự kiến: {actionShortLabel(liveAdvice.recommendedAction, heroToCallWhileWaiting)} ·
                Eq {Math.round(liveAdvice.equityPct)}%
              </span>
            )}

            <div className="flex-1" />

            {pendingPreAction ? (
              <span
                className="rounded-full px-2.5 py-0.5 text-[10.5px] font-bold"
                style={{
                  background: 'color-mix(in srgb, var(--casino-gold) 22%, transparent)',
                  color: 'var(--casino-gold)',
                }}
              >
                Đã đặt:{' '}
                {pendingPreAction.kind === 'checkFold'
                  ? l10n.preActionCheckFold
                  : pendingPreAction.kind === 'checkOnly'
                    ? l10n.preActionCheck
                    : pendingPreAction.kind === 'callAmount'
                      ? l10n.preActionCall(pendingPreAction.amount)
                      : pendingPreAction.kind === 'betOrRaise'
                        ? `Raise $${pendingPreAction.amount}`
                        : '✨ Theo AI tự động'}
              </span>
            ) : canFastForward ? (
              <button
                onClick={onFastForward}
                className="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-[12px] font-bold text-black shadow transition active:scale-95"
                style={{ background: 'var(--casino-gold)' }}
              >
                <FastForward size={13} />
                <span>{l10n.fastForwardButton}</span>
              </button>
            ) : null}
          </div>

          {heroCanPreAct && (
            <div className="flex flex-wrap items-center gap-1.5">
              <span className="text-[10.5px] font-semibold text-[var(--casino-text-muted)]">
                Chọn trước:
              </span>
              <PreActionPill
                title={l10n.preActionCheckFold}
                selected={pendingPreAction?.kind === 'checkFold'}
                onClick={() => onTogglePreAction({ kind: 'checkFold' })}
              />
              {heroToCallWhileWaiting === 0 ? (
                <PreActionPill
                  title={l10n.preActionCheck}
                  selected={pendingPreAction?.kind === 'checkOnly'}
                  onClick={() => onTogglePreAction({ kind: 'checkOnly' })}
                />
              ) : (
                <PreActionPill
                  title={l10n.preActionCall(heroToCallWhileWaiting)}
                  selected={pendingPreAction?.kind === 'callAmount'}
                  onClick={() =>
                    onTogglePreAction({ kind: 'callAmount', amount: heroToCallWhileWaiting })
                  }
                />
              )}

              {projectedLegalActions &&
                (projectedLegalActions.canBet || projectedLegalActions.canRaise) && (
                  <div className="flex items-center gap-1">
                    <button
                      onClick={() => onAdjustPreActionRaise(-5)}
                      className="flex h-7 w-7 items-center justify-center rounded-md bg-[var(--casino-surface-elevated)] text-[var(--casino-text)] active:scale-95"
                    >
                      <Minus size={11} />
                    </button>
                    <PreActionPill
                      title={`${projectedLegalActions.canBet ? 'Bet' : 'Raise'} $${Math.max(
                        projectedLegalActions.minBetOrRaiseTo,
                        Math.min(projectedLegalActions.maxBetOrRaiseTo, preActionRaiseAmount)
                      )}`}
                      selected={pendingPreAction?.kind === 'betOrRaise'}
                      onClick={() =>
                        onTogglePreAction({
                          kind: 'betOrRaise',
                          amount: Math.max(
                            projectedLegalActions.minBetOrRaiseTo,
                            Math.min(projectedLegalActions.maxBetOrRaiseTo, preActionRaiseAmount)
                          ),
                        })
                      }
                    />
                    <button
                      onClick={() => onAdjustPreActionRaise(5)}
                      className="flex h-7 w-7 items-center justify-center rounded-md bg-[var(--casino-surface-elevated)] text-[var(--casino-text)] active:scale-95"
                    >
                      <Plus size={11} />
                    </button>
                  </div>
                )}

              {aiSupportEnabled && (
                <>
                  <div className="flex-1" />

                  <PreActionPill
                    title="✨ Theo AI tự động"
                    selected={pendingPreAction?.kind === 'followAI'}
                    accent="var(--casino-emerald)"
                    onClick={() => onTogglePreAction({ kind: 'followAI' })}
                  />
                </>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
};

const ActionButton: React.FC<{
  title: string;
  subtitle: string;
  color: string;
  isRecommended: boolean;
  onClick: () => void;
}> = ({ title, subtitle, color, isRecommended, onClick }) => (
  <button
    onClick={onClick}
    className="relative flex min-h-[46px] min-w-[114px] flex-col items-center justify-center rounded-[10px] px-3.5 text-white transition active:scale-95"
    style={{
      background: `linear-gradient(180deg, ${color}, color-mix(in srgb, ${color} 78%, black))`,
      border: `${isRecommended ? 2.4 : 0.8}px solid ${
        isRecommended ? 'var(--casino-gold)' : 'rgba(255,255,255,0.24)'
      }`,
      boxShadow: isRecommended
        ? '0 2px 10px rgba(217, 177, 95, 0.45)'
        : `0 2px 6px color-mix(in srgb, ${color} 35%, transparent)`,
    }}
  >
    {isRecommended && (
      <span
        className="absolute -top-2 right-1.5 rounded-full px-1.5 py-0.5 text-[8px] font-black text-black"
        style={{ background: 'var(--casino-gold)' }}
      >
        GỢI Ý
      </span>
    )}
    <span className="text-[13px] font-bold leading-tight">{title}</span>
    <span className="font-mono-num text-[10px] font-medium opacity-92">{subtitle}</span>
  </button>
);

const PreActionPill: React.FC<{
  title: string;
  selected: boolean;
  accent?: string;
  onClick: () => void;
}> = ({ title, selected, accent = 'var(--casino-gold)', onClick }) => (
  <button
    onClick={onClick}
    className="flex items-center gap-1.5 rounded-[7px] px-2.5 py-1.5 text-[11.5px] font-semibold transition active:scale-95"
    style={{
      background: selected
        ? `color-mix(in srgb, ${accent} 24%, transparent)`
        : 'var(--casino-surface-elevated)',
      color: selected ? accent : 'var(--casino-text-secondary)',
      border: `1px solid ${selected ? accent : 'var(--casino-border)'}`,
    }}
  >
    {selected ? <CheckSquare size={12} /> : <Square size={12} />}
    <span className="whitespace-nowrap">{title}</span>
  </button>
);
