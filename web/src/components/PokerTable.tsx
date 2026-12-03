import React, { useEffect, useMemo, useRef, useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import {
  ArrowUpCircle,
  Banknote,
  Crown,
  Flame,
  MessageSquare,
  Play,
  Send,
  ShieldCheck,
  Sparkles,
} from 'lucide-react';
import type {
  ActionSpotlight,
  Card,
  ChipFlightCue,
  GameConfig,
  GameState,
  RoomSummary,
  Street,
  TableChatEntry,
} from '../types/poker';
import { FELT_PALETTES } from '../theme/casinoTheme';
import { getL10n, PokerCurrency } from '../i18n/localization';
import { PlayingCard } from './PlayingCard';
import { CasinoChipStack, ChipTossFlight } from './ChipStack';
import { SeatPlate } from './SeatPlate';

interface SeatCoord {
  x: number;
  y: number;
}

/** Exact normalized oval coordinates ported 1:1 from `PokerTableView.swift` */
function seatCoordinates(count: number): SeatCoord[] {
  if (count === 8) {
    return [
      { x: 0.50, y: 0.87 },
      { x: 0.18, y: 0.78 },
      { x: 0.09, y: 0.48 },
      { x: 0.19, y: 0.18 },
      { x: 0.50, y: 0.11 },
      { x: 0.81, y: 0.18 },
      { x: 0.91, y: 0.48 },
      { x: 0.82, y: 0.78 },
    ];
  }
  if (count === 9) {
    return [
      { x: 0.50, y: 0.87 },
      { x: 0.21, y: 0.81 },
      { x: 0.09, y: 0.53 },
      { x: 0.16, y: 0.22 },
      { x: 0.39, y: 0.11 },
      { x: 0.61, y: 0.11 },
      { x: 0.84, y: 0.22 },
      { x: 0.91, y: 0.53 },
      { x: 0.79, y: 0.81 },
    ];
  }
  return [
    { x: 0.50, y: 0.87 },
    { x: 0.22, y: 0.81 },
    { x: 0.09, y: 0.57 },
    { x: 0.13, y: 0.27 },
    { x: 0.32, y: 0.12 },
    { x: 0.50, y: 0.10 },
    { x: 0.68, y: 0.12 },
    { x: 0.87, y: 0.27 },
    { x: 0.91, y: 0.57 },
    { x: 0.78, y: 0.81 },
  ];
}

const STREETS: Street[] = ['preflop', 'flop', 'turn', 'river'];

interface PokerTableProps {
  room: RoomSummary | null;
  state: GameState;
  config: GameConfig;
  viewerSeatIndex: number | null;
  currentRaiserSeat: number | null;
  actionSpotlight: ActionSpotlight | null;
  flyingChips: ChipFlightCue[];
  onChipFlightDone: (id: string) => void;
  botDramaBySeat: Record<number, string>;
  thinkingAiSeat: number | null;
  turnDeadlineMs: number | null;
  turnTotalMs: number | null;
  chatMessages: TableChatEntry[];
  onSendChat: (text: string) => void;
  onNextHand: () => void;
  onRebuy: () => void;
  onSitAtSeat: (seatIndex: number) => void;
  pendingJoinNextHand: boolean;
}

export const PokerTable: React.FC<PokerTableProps> = ({
  room,
  state,
  config,
  viewerSeatIndex,
  currentRaiserSeat,
  actionSpotlight,
  flyingChips,
  onChipFlightDone,
  botDramaBySeat,
  thinkingAiSeat,
  turnDeadlineMs,
  turnTotalMs,
  chatMessages,
  onSendChat,
  onNextHand,
  onRebuy,
  onSitAtSeat,
  pendingJoinNextHand,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ w: 960, h: 640 });
  const [chatDraft, setChatDraft] = useState('');
  const [showFairModal, setShowFairModal] = useState(false);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      for (const e of entries) {
        setSize({ w: e.contentRect.width, h: e.contentRect.height });
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const palette = FELT_PALETTES[config.tableConcept];
  const l10n = getL10n(config.language);
  const coords = seatCoordinates(state.players.length);

  // Rotate display seats so local player always sits at bottom-center `coords[0]`!
  const anchorSeat = viewerSeatIndex ?? 0;
  const displaySlotBySeat = useMemo(() => {
    const map = new Map<number, number>();
    const n = state.players.length;
    for (let i = 0; i < n; i++) {
      const p = state.players[i];
      const slot = (p.seatIndex - anchorSeat + n) % n;
      map.set(p.seatIndex, slot);
    }
    return map;
  }, [state.players, anchorSeat]);

  const coordForSeat = (seatIdx: number): SeatCoord => {
    const slot = displaySlotBySeat.get(seatIdx) ?? 0;
    return coords[slot] ?? { x: 0.5, y: 0.5 };
  };

  const betSpotPt = (coord: SeatCoord) => ({
    x: size.w * (coord.x + (0.5 - coord.x) * 0.34),
    y: size.h * (coord.y + (0.48 - coord.y) * 0.34),
  });

  const potCenter = { x: size.w * 0.5, y: size.h * 0.39 };

  const totalPot =
    state.committedPot + state.players.reduce((acc, p) => acc + p.currentStreetBet, 0);

  const winnerSeats = useMemo(() => new Set(state.winners.map((w) => w.seatIndex)), [state.winners]);

  const highlightInfo = useMemo(() => {
    const bestFive = new Set<number>();
    const core = new Set<number>();
    if (state.isHandFinished && state.winners.length > 0) {
      let hasShowdownCards = false;
      for (const w of state.winners) {
        if (w.bestFiveCardIds && w.bestFiveCardIds.length > 0) {
          hasShowdownCards = true;
          for (const id of w.bestFiveCardIds) bestFive.add(id);
        }
      }
      return {
        bestFive,
        core,
        isWinnerHighlight: true,
        isFoldWin: !hasShowdownCards,
      };
    }
    return {
      bestFive,
      core,
      isWinnerHighlight: false,
      isFoldWin: false,
    };
  }, [state.isHandFinished, state.winners]);

  const localPlayer =
    viewerSeatIndex !== null ? state.players.find((p) => p.seatIndex === viewerSeatIndex) : null;
  const needsRebuy = (localPlayer?.chips ?? 1000) < state.bigBlind;

  const ovalW = Math.max(320, size.w * 0.8);
  const ovalH = Math.max(240, size.h * 0.72);
  const streetIdx = STREETS.indexOf(state.street);

  return (
    <div
      ref={containerRef}
      className="relative h-full w-full overflow-hidden transition-colors duration-500"
      style={{
        background: `radial-gradient(circle at 50% 48%, ${palette.backdropCenter} 80px, var(--casino-bg) ${Math.max(size.w, size.h) * 0.78}px)`,
      }}
    >
      {/* Stitched leather/mahogany outer rail + 3-stop velvet felt oval */}
      <div
        className="absolute left-1/2 top-[49%] -translate-x-1/2 -translate-y-1/2 transition-all duration-500"
        style={{ width: ovalW, height: ovalH }}
      >
        {/* Outer Rail */}
        <div
          className="relative h-full w-full rounded-full"
          style={{
            background: `linear-gradient(180deg, ${palette.railLight}, ${palette.railDark})`,
            border: '1.2px solid rgba(255,255,255,0.14)',
            boxShadow: '0 14px 36px rgba(0,0,0,0.68)',
          }}
        >
          {/* Dashed gold stitching */}
          <div
            className="pointer-events-none absolute inset-[7px] rounded-full"
            style={{
              border: `1.2px dashed color-mix(in srgb, ${palette.trimAccent} 36%, transparent)`,
            }}
          />

          {/* Inner Felt */}
          <div
            className="absolute inset-[16px] overflow-hidden rounded-full"
            style={{
              background: `radial-gradient(circle at center, ${palette.feltCenter} 10%, ${palette.feltMid} 56%, ${palette.feltEdge} 100%)`,
              border: '3.5px solid rgba(0,0,0,0.45)',
            }}
          >
            {/* Inner subtle gold betting line */}
            <div
              className="pointer-events-none absolute inset-[18px] rounded-full"
              style={{
                border: `1.2px solid color-mix(in srgb, ${palette.trimAccent} 28%, transparent)`,
              }}
            />

            {/* Engraved table crest watermark */}
            <div
              className="pointer-events-none absolute left-1/2 -translate-x-1/2 whitespace-nowrap text-[10px] font-bold tracking-[2.2px]"
              style={{
                top: '18%',
                color: `color-mix(in srgb, ${palette.trimAccent} 18%, transparent)`,
              }}
            >
              POKER TRAINER · $5/$10 FULL-RING
            </div>
          </div>
        </div>
      </div>

      {/* Center table overlay: spotlight, street progress, pot, 5 board slots, winner pill & ticker */}
      <div className="pointer-events-none absolute left-1/2 top-[48%] z-10 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-2">
        {/* Raise / All-in Spotlight Banner */}
        <AnimatePresence>
          {actionSpotlight && !state.isHandFinished && (
            <motion.div
              key={`${actionSpotlight.seatIndex}-${actionSpotlight.title}`}
              initial={{ scale: 0.85, opacity: 0, y: -4 }}
              animate={{ scale: 1, opacity: 1, y: 0 }}
              exit={{ opacity: 0 }}
              className="flex items-center gap-1.5 rounded-full px-3 py-1 text-white shadow-lg"
              style={{
                background:
                  actionSpotlight.kind === 'allIn'
                    ? 'linear-gradient(180deg, var(--casino-danger), rgb(166, 31, 41))'
                    : 'linear-gradient(180deg, rgb(245, 128, 26), rgb(199, 87, 10))',
                border: '1px solid rgba(255,255,255,0.45)',
              }}
            >
              {actionSpotlight.kind === 'allIn' ? <Flame size={13} /> : <ArrowUpCircle size={13} />}
              <span className="text-[11.5px] font-extrabold">
                {actionSpotlight.position} {actionSpotlight.playerName}
              </span>
              <span className="opacity-70">·</span>
              <span className="text-[11.5px] font-black uppercase">{actionSpotlight.title}</span>
              <span className="font-mono-num text-[10.5px] font-bold opacity-90">
                ({actionSpotlight.subtitle})
              </span>
            </motion.div>
          )}
        </AnimatePresence>

        {/* Street progress pill & Pot badge */}
        <div className="flex items-center gap-2">
          <div
            className="flex items-center gap-1.5 rounded-full bg-black/55 px-2.5 py-1"
            style={{ border: '0.8px solid rgba(255,255,255,0.14)' }}
          >
            <span className="text-[10.5px] font-bold" style={{ color: palette.trimAccent }}>
              {l10n.handLabel(state.handNumber)}
            </span>
            <div className="flex items-center gap-1">
              {STREETS.map((st, idx) => (
                <span
                  key={st}
                  className="rounded-full transition-all"
                  style={{
                    width: idx === streetIdx ? 6.5 : 4.5,
                    height: idx === streetIdx ? 6.5 : 4.5,
                    background: idx <= streetIdx ? palette.trimAccent : 'rgba(255,255,255,0.22)',
                  }}
                />
              ))}
            </div>
            <span className="text-[10.5px] font-extrabold uppercase text-white">
              {state.street}
            </span>
          </div>

          <motion.div
            key={totalPot}
            initial={{ scale: 0.96 }}
            animate={{ scale: 1 }}
            className="flex items-center gap-1.5 rounded-full bg-black/60 px-3 py-1 shadow"
            style={{ border: `1px solid color-mix(in srgb, ${palette.trimAccent} 48%, transparent)` }}
          >
            <CasinoChipStack amount={totalPot} />
            <span className="font-mono-num text-[13.5px] font-extrabold text-white">
              POT: {PokerCurrency.formatChips(totalPot)}
            </span>
            <span
              className="font-mono-num text-[11px] font-semibold"
              style={{ color: palette.trimAccent }}
            >
              · {PokerCurrency.formatBb(totalPot)}
            </span>
          </motion.div>
        </div>

        {/* 5 Staggered Community Card Slots */}
        <div className="flex items-center gap-2 pointer-events-auto">
          {[0, 1, 2, 3, 4].map((index) => {
            const card: Card | null = state.communityCards[index] ?? null;
            const isWinBoard =
              card !== null &&
              highlightInfo.isWinnerHighlight &&
              !highlightInfo.isFoldWin &&
              highlightInfo.bestFive.has(card.id);
            const isDimmed =
              card !== null &&
              highlightInfo.isWinnerHighlight &&
              !highlightInfo.isFoldWin &&
              highlightInfo.bestFive.size > 0 &&
              !isWinBoard;

            return card ? (
              <motion.div
                key={`${state.handNumber}-b-${index}-${card.id}`}
                initial={{ scale: 0.74, y: -14, opacity: 0 }}
                animate={{ scale: 1, y: 0, opacity: 1 }}
                transition={{
                  type: 'spring',
                  stiffness: 290,
                  damping: 22,
                  delay: index < 3 ? index * 0.065 : 0.02,
                }}
              >
                <PlayingCard
                  card={card}
                  faceDown={false}
                  fourColorDeck={config.fourColorDeck}
                  width={58}
                  height={82}
                  highlightGold={isWinBoard}
                  isDimmed={isDimmed}
                  deckStyle={config.cardDeckStyle}
                  interactiveHover
                />
              </motion.div>
            ) : (
              <div
                key={`empty-${index}`}
                className="h-[82px] w-[58px] rounded-[8.5px] bg-black/18"
                style={{
                  border: `1.1px dashed color-mix(in srgb, ${palette.trimAccent} 24%, transparent)`,
                }}
              />
            );
          })}
        </div>

        {/* Winner Banner Pill & Click-to-Next-Hand Button */}
        <AnimatePresence>
          {state.isHandFinished && state.winners.length > 0 && (
            <motion.div
              initial={{ scale: 0.82, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ opacity: 0 }}
              className="pointer-events-auto flex flex-col items-center gap-1.5"
            >
              <motion.div
                animate={{
                  boxShadow: [
                    `0 0 6px color-mix(in srgb, ${palette.trimAccent} 35%, transparent)`,
                    `0 0 18px color-mix(in srgb, ${palette.trimAccent} 75%, transparent)`,
                    `0 0 6px color-mix(in srgb, ${palette.trimAccent} 35%, transparent)`,
                  ],
                }}
                transition={{ duration: 1.8, repeat: Infinity }}
                className="flex items-center gap-1.5 rounded-full px-3.5 py-1 text-[12px] font-extrabold text-black"
                style={{
                  background: `linear-gradient(135deg, ${palette.trimAccent}, rgb(245, 214, 128))`,
                  border: '1px solid rgba(255,255,255,0.55)',
                }}
              >
                <Crown size={13} />
                <span>
                  {state.winners[0].playerName} +
                  {PokerCurrency.formatChips(state.winners[0].amountWonChips)} ·{' '}
                  {state.winners[0].handDescription}
                </span>
              </motion.div>

              <button
                onClick={needsRebuy ? onRebuy : onNextHand}
                className="flex items-center gap-1.5 rounded-full px-3.5 py-1 text-[11.5px] font-extrabold text-black shadow-md transition active:scale-95"
                style={{
                  background: needsRebuy ? 'var(--casino-gold)' : 'var(--casino-emerald)',
                }}
              >
                {needsRebuy ? <Banknote size={13} /> : <Play size={12} fill="currentColor" />}
                <span>{needsRebuy ? l10n.rebuyButton : 'Ván tiếp theo ↵'}</span>
              </button>
            </motion.div>
          )}
        </AnimatePresence>

        {/* Recent 3 action lines ticker */}
        {state.actionLog.length > 0 && (
          <div className="flex flex-col items-center gap-0.5 rounded-lg border border-white/10 bg-black/40 px-2.5 py-1">
            {state.actionLog.slice(-3).map((evt) => (
              <div
                key={evt.id}
                className="font-mono-num text-[10px]"
                style={{
                  color: evt.isHero ? palette.trimAccent : 'rgba(255,255,255,0.74)',
                }}
              >
                {evt.position} {evt.playerName}: {evt.displayText}
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Golden Winner Sparkles */}
      {state.isHandFinished && state.winners.length > 0 && (
        <div className="pointer-events-none absolute left-1/2 top-[44%] z-10 h-[140px] w-[320px] -translate-x-1/2 -translate-y-1/2">
          {[
            { x: -120, y: -28, s: 1.0 },
            { x: 125, y: -24, s: 0.85 },
            { x: -85, y: 36, s: 0.75 },
            { x: 90, y: 32, s: 0.9 },
            { x: 0, y: -48, s: 1.1 },
          ].map((sp, i) => (
            <motion.div
              key={i}
              animate={{
                scale: [0.35, sp.s, 0.35],
                opacity: [0.15, 0.92, 0.15],
                y: [sp.y + 4, sp.y - 6, sp.y + 4],
              }}
              transition={{ duration: 1.9, repeat: Infinity, delay: i * 0.14 }}
              className="absolute left-1/2 top-1/2"
              style={{ marginLeft: sp.x, color: palette.trimAccent }}
            >
              <Sparkles size={i === 4 ? 16 : 12} />
            </motion.div>
          ))}
        </div>
      )}

      {/* Inner-table street bet chips for each player */}
      {state.players.map((player) => {
        if (player.currentStreetBet <= 0) return null;
        const coord = coordForSeat(player.seatIndex);
        const pt = betSpotPt(coord);
        const isRaiserBet = currentRaiserSeat === player.seatIndex;
        return (
          <motion.div
            key={`bet-${player.seatIndex}`}
            initial={{ scale: 0.7, opacity: 0 }}
            animate={{ scale: 1, opacity: 1 }}
            style={{
              left: pt.x,
              top: pt.y,
              background: isRaiserBet ? 'rgba(87, 36, 10, 0.94)' : 'rgba(0, 0, 0, 0.72)',
              border: `${isRaiserBet ? 1.5 : 0.8}px solid ${
                isRaiserBet
                  ? 'rgb(255, 143, 26)'
                  : `color-mix(in srgb, ${palette.trimAccent} 50%, transparent)`
              }`,
            }}
            className="absolute z-10 flex -translate-x-1/2 -translate-y-1/2 items-center gap-1 rounded-full px-2 py-0.5 shadow"
          >
            <CasinoChipStack amount={player.currentStreetBet} />
            <span className="font-mono-num text-[11px] font-extrabold text-white">
              {PokerCurrency.formatChips(player.currentStreetBet)}
            </span>
          </motion.div>
        );
      })}

      {/* Player seats around oval */}
      {state.players.map((player) => {
        const coord = coordForSeat(player.seatIndex);
        const isLocal = viewerSeatIndex === player.seatIndex;
        return (
          <div
            key={`seat-${player.seatIndex}`}
            className="absolute z-20 -translate-x-1/2 -translate-y-1/2"
            style={{ left: size.w * coord.x, top: size.h * coord.y }}
          >
            <SeatPlate
              player={player}
              isLocalViewer={isLocal}
              isButton={state.buttonSeatIndex === player.seatIndex}
              isCurrentActor={!state.isHandFinished && state.currentActorSeatIndex === player.seatIndex}
              isCurrentRaiser={!state.isHandFinished && currentRaiserSeat === player.seatIndex}
              isThinkingWithAI={thinkingAiSeat === player.seatIndex}
              isWinner={state.isHandFinished && winnerSeats.has(player.seatIndex)}
              showArchetype={config.showBotArchetypes}
              showHud={config.showBotHud}
              fourColorDeck={config.fourColorDeck}
              deckStyle={config.cardDeckStyle}
              bestFiveCardIds={highlightInfo.bestFive}
              coreCardIds={highlightInfo.core}
              isWinnerHighlight={highlightInfo.isWinnerHighlight}
              isFoldWin={highlightInfo.isFoldWin}
              botDramaNote={botDramaBySeat[player.seatIndex]}
              revealBotCards={config.revealBotCardsAtEnd}
              turnDeadlineMs={turnDeadlineMs}
              turnTotalMs={turnTotalMs}
              canClickToSit={viewerSeatIndex === null && !player.isHuman}
              onSitHere={() => onSitAtSeat(player.seatIndex)}
            />
          </div>
        );
      })}

      {/* Parabolic Chip-Toss Animations */}
      {flyingChips.map((cue) => {
        const c = coordForSeat(cue.route.seatIndex);
        const seatPt = { x: size.w * c.x, y: size.h * c.y };
        const bPt = betSpotPt(c);
        const [start, end] =
          cue.route.kind === 'seatToBetSpot'
            ? [seatPt, bPt]
            : cue.route.kind === 'betSpotToPot'
              ? [bPt, potCenter]
              : [potCenter, seatPt];
        return (
          <ChipTossFlight
            key={cue.id}
            start={start}
            end={end}
            amount={cue.amount}
            isAggressive={cue.isAggressive}
            onDone={() => onChipFlightDone(cue.id)}
          />
        );
      })}

      {/* Pending Join Next Hand Notice */}
      {pendingJoinNextHand && (
        <div className="absolute left-1/2 top-3 z-30 -translate-x-1/2 rounded-full border border-emerald-400/40 bg-black/75 px-4 py-1 text-[11.5px] font-bold text-emerald-300 shadow">
          Đã giữ ghế! Bạn sẽ tự động vào bài ngay ván tiếp theo...
        </div>
      )}

      {/* Provably Fair SHA-256 Lock Badge (top-right of felt) */}
      {state.deckCommitment && (
        <button
          onClick={() => setShowFairModal((v) => !v)}
          className="absolute right-3 top-3 z-30 flex items-center gap-1.5 rounded-full border border-white/15 bg-black/55 px-2.5 py-1 text-[10px] font-semibold text-emerald-300 transition hover:bg-black/75"
          title="Xác minh chia bài ngẫu nhiên CSPRNG Provably Fair (SHA-256 Commit-Reveal)"
        >
          <ShieldCheck size={12} />
          <span className="font-mono-num">
            Fair #{state.handNumber}: {state.deckCommitment.slice(0, 8)}…
          </span>
        </button>
      )}

      {showFairModal && (
        <div className="absolute right-3 top-11 z-40 w-[330px] rounded-xl border border-emerald-400/35 bg-[#121920]/95 p-3 text-[11px] text-white shadow-2xl backdrop-blur">
          <div className="mb-1.5 flex items-center justify-between font-bold text-emerald-300">
            <span className="flex items-center gap-1.5">
              <ShieldCheck size={14} /> Provably Fair Deck Audit
            </span>
            <button onClick={() => setShowFairModal(false)} className="text-white/60 hover:text-white">
              ✕
            </button>
          </div>
          <p className="mb-2 text-white/70">
            Bộ bài được xáo bằng ChaCha20 CSPRNG và khóa SHA-256 trước khi chia. Salt & thứ tự bài chỉ mở sau khi kết thúc ván.
          </p>
          <div className="space-y-1 font-mono-num text-[10px]">
            <div>
              <span className="text-white/50">SHA-256 Commit:</span>
              <div className="break-all rounded bg-black/45 p-1 text-amber-300">
                {state.deckCommitment}
              </div>
            </div>
            {state.deckReveal ? (
              <>
                <div>
                  <span className="text-white/50">Server Salt (Revealed):</span>
                  <div className="break-all rounded bg-black/45 p-1 text-emerald-300">
                    {state.deckReveal.serverSalt}
                  </div>
                </div>
                <div>
                  <span className="text-white/50">Deck Seed Formula:</span>
                  <div className="rounded bg-black/45 p-1 text-white/75">
                    SHA256(&quot;{state.deckReveal.handNumber}:deck_csv:salt&quot;) ✓ Verified
                  </div>
                </div>
              </>
            ) : (
              <div className="text-amber-300/90">
                🔒 Ván đang diễn ra — salt sẽ được công khai ngay sau showdown/fold.
              </div>
            )}
          </div>
        </div>
      )}

      {/* Floating Multiplayer Room Chat Box (bottom-left matching LAN chat overlay) */}
      {room && (
        <div className="absolute bottom-2.5 left-3 z-30 w-[236px] rounded-[10px] border border-white/10 bg-black/55 p-2 backdrop-blur-sm">
          <div className="mb-1 flex items-center justify-between text-[10px] font-bold text-[var(--casino-gold)]">
            <span className="flex items-center gap-1 truncate">
              <MessageSquare size={11} />
              <span className="truncate">
                {room.name} ({room.humanCount}👤 · {room.botCount}🤖)
              </span>
            </span>
          </div>
          <div className="mb-1.5 max-h-[54px] space-y-0.5 overflow-y-auto text-[10px]">
            {chatMessages.length === 0 ? (
              <div className="text-white/45">Nhắn tin cùng mọi người trên bàn...</div>
            ) : (
              chatMessages.slice(-4).map((m) => (
                <div key={m.id} className="truncate text-white/90">
                  <span className="font-bold text-amber-300">{m.senderName}:</span> {m.text}
                </div>
              ))
            )}
          </div>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (!chatDraft.trim()) return;
              onSendChat(chatDraft);
              setChatDraft('');
            }}
            className="flex items-center gap-1"
          >
            <input
              value={chatDraft}
              onChange={(e) => setChatDraft(e.target.value)}
              placeholder="Nhắn bàn..."
              maxLength={200}
              className="w-full rounded bg-black/50 px-2 py-1 text-[10.5px] text-white outline-none placeholder:text-white/40 focus:ring-1 focus:ring-amber-400/60"
            />
            <button
              type="submit"
              className="flex h-6 w-6 shrink-0 items-center justify-center rounded bg-[var(--casino-gold)] text-black"
            >
              <Send size={10} />
            </button>
          </form>
        </div>
      )}
    </div>
  );
};
