import React, { useEffect, useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import {
  ArrowUp,
  ArrowUpCircle,
  Brain,
  Check,
  Circle,
  Flame,
  MessageCircle,
  Minus,
  WifiOff,
  X,
} from 'lucide-react';
import type { ActionDisplayKind, CardDeckStyle, Player } from '../types/poker';
import { PokerCurrency } from '../i18n/localization';
import {
  actionBadgeColor,
  archetypeColor,
  archetypeShortTag,
  positionBadgeColor,
} from '../theme/casinoTheme';
import { PlayingCard } from './PlayingCard';

interface SeatPlateProps {
  player: Player;
  isLocalViewer: boolean;
  isButton: boolean;
  isCurrentActor: boolean;
  isCurrentRaiser: boolean;
  isThinkingWithAI: boolean;
  isWinner: boolean;
  showArchetype: boolean;
  showHud: boolean;
  fourColorDeck: boolean;
  deckStyle: CardDeckStyle;
  bestFiveCardIds: Set<number>;
  coreCardIds: Set<number>;
  isWinnerHighlight: boolean;
  isFoldWin: boolean;
  botDramaNote?: string;
  revealBotCards: boolean;
  turnDeadlineMs: number | null;
  turnTotalMs: number | null;
  canClickToSit: boolean;
  onSitHere?: () => void;
}

export const SeatPlate: React.FC<SeatPlateProps> = ({
  player,
  isLocalViewer,
  isButton,
  isCurrentActor,
  isCurrentRaiser,
  isThinkingWithAI,
  isWinner,
  showArchetype,
  showHud,
  fourColorDeck,
  deckStyle,
  bestFiveCardIds,
  coreCardIds,
  isWinnerHighlight,
  isFoldWin,
  botDramaNote,
  revealBotCards,
  turnDeadlineMs,
  turnTotalMs,
  canClickToSit,
  onSitHere,
}) => {
  const [timerPct, setTimerPct] = useState(100);

  useEffect(() => {
    if (!isCurrentActor || !turnDeadlineMs || !turnTotalMs) {
      setTimerPct(100);
      return;
    }
    const update = () => {
      const rem = Math.max(0, turnDeadlineMs - Date.now());
      setTimerPct(Math.max(0, Math.min(100, (rem / turnTotalMs) * 100)));
    };
    update();
    const id = setInterval(update, 120);
    return () => clearInterval(id);
  }, [isCurrentActor, turnDeadlineMs, turnTotalMs]);

  const cardW = isLocalViewer ? 46 : 33;
  const cardH = isLocalViewer ? 64 : 46;
  const boxWidth = isLocalViewer ? 182 : 152;

  const faceUp =
    isLocalViewer || player.revealedAtShowdown || (revealBotCards && isWinner && player.holeCards.length === 2);

  const hasCards = !player.isSittingOut && (player.holeCards.length === 2 || (!isLocalViewer && !player.isFolded));
  const c0 = player.holeCards[0] ?? null;
  const c1 = player.holeCards[1] ?? null;

  const winGoldC0 =
    isWinnerHighlight && isWinner && (isFoldWin || (faceUp && c0 !== null && bestFiveCardIds.has(c0.id)));
  const winGoldC1 =
    isWinnerHighlight && isWinner && (isFoldWin || (faceUp && c1 !== null && bestFiveCardIds.has(c1.id)));
  const liveHitC0 = !isWinnerHighlight && faceUp && isLocalViewer && c0 !== null && coreCardIds.has(c0.id);
  const liveHitC1 = !isWinnerHighlight && faceUp && isLocalViewer && c1 !== null && coreCardIds.has(c1.id);

  const dimC0 =
    isWinnerHighlight &&
    (!isWinner || (!isFoldWin && faceUp && bestFiveCardIds.size > 0 && c0 !== null && !bestFiveCardIds.has(c0.id)));
  const dimC1 =
    isWinnerHighlight &&
    (!isWinner || (!isFoldWin && faceUp && bestFiveCardIds.size > 0 && c1 !== null && !bestFiveCardIds.has(c1.id)));

  const winnerCardScale = !isLocalViewer && isWinnerHighlight && isWinner ? 1.1 : 1.0;

  const seatBg =
    isCurrentRaiser && !player.isFolded
      ? 'rgba(61, 31, 13, 0.95)'
      : player.isHero
        ? 'rgba(20, 36, 48, 0.95)'
        : 'rgba(19, 25, 33, 0.92)';

  const borderColor = isWinner
    ? 'rgb(61, 214, 138)'
    : player.isAllIn && !player.isFolded
      ? 'var(--casino-danger)'
      : isCurrentRaiser && !player.isFolded
        ? 'rgb(255, 143, 26)'
        : player.isHero
          ? 'rgba(230, 184, 97, 0.55)'
          : 'rgba(255, 255, 255, 0.16)';

  const shadowGlow = isWinner
    ? '0 0 16px rgba(61, 214, 138, 0.62)'
    : isCurrentRaiser && !player.isFolded
      ? '0 0 15px rgba(255, 133, 20, 0.55)'
      : isCurrentActor
        ? '0 0 16px rgba(240, 194, 97, 0.62)'
        : '0 3px 8px rgba(0, 0, 0, 0.45)';

  const posColor = positionBadgeColor(player.position);
  const vpip = player.hud.handsPlayed > 0 ? Math.round((player.hud.vpipHands / player.hud.handsPlayed) * 100) : 0;
  const pfr = player.hud.handsPlayed > 0 ? Math.round((player.hud.pfrHands / player.hud.handsPlayed) * 100) : 0;
  const winRate = player.hud.handsPlayed > 0 ? Math.round((player.hud.handsWon / player.hud.handsPlayed) * 100) : 0;

  return (
    <div className="flex flex-col items-center gap-1 select-none">
      {/* Hole cards with fan tilt, hit/win highlights & fold muck toss */}
      {hasCards && (
        <motion.div
          animate={{
            scale: (player.isFolded ? 0.65 : 1.0) * winnerCardScale,
            rotate: player.isFolded ? 16 : 0,
            y: player.isFolded ? -18 : isWinner && isWinnerHighlight ? 0 : 4,
            opacity: player.isFolded ? 0 : 1,
          }}
          transition={{ duration: 0.36, ease: 'easeOut' }}
          className="flex items-center"
          style={{ gap: isLocalViewer ? 5 : 3 }}
        >
          <PlayingCard
            card={c0}
            faceDown={!faceUp}
            fourColorDeck={fourColorDeck}
            width={cardW}
            height={cardH}
            highlightGold={winGoldC0}
            isHighlightedHit={liveHitC0}
            isDimmed={dimC0}
            deckStyle={deckStyle}
            interactiveHover={isLocalViewer && !player.isFolded}
            rotateDeg={isLocalViewer && !player.isFolded ? -3.5 : 0}
          />
          <PlayingCard
            card={c1}
            faceDown={!faceUp}
            fourColorDeck={fourColorDeck}
            width={cardW}
            height={cardH}
            highlightGold={winGoldC1}
            isHighlightedHit={liveHitC1}
            isDimmed={dimC1}
            deckStyle={deckStyle}
            interactiveHover={isLocalViewer && !player.isFolded}
            rotateDeg={isLocalViewer && !player.isFolded ? 3.5 : 0}
          />
        </motion.div>
      )}

      {/* Main seat plate */}
      <motion.div
        animate={{
          opacity: player.isFolded ? 0.42 : 1,
          scale: isWinner ? 1.035 : 1,
        }}
        transition={{ type: 'spring', stiffness: 300, damping: 24 }}
        onClick={() => canClickToSit && onSitHere?.()}
        className={`relative rounded-[11px] ${
          isCurrentActor && !player.isFolded ? 'actor-sweep-border' : ''
        } ${canClickToSit ? 'cursor-pointer hover:ring-2 hover:ring-emerald-400/70' : ''}`}
        style={{
          width: boxWidth,
          background: `linear-gradient(180deg, rgba(255,255,255,0.08) 0%, rgba(255,255,255,0) 48%), ${seatBg}`,
          border:
            isCurrentActor && !player.isFolded
              ? '1px solid transparent'
              : `${isCurrentRaiser || isWinner ? 2.4 : 1}px solid ${borderColor}`,
          boxShadow: shadowGlow,
        }}
      >
        <div className="px-2 py-1.5">
          {/* Row 1: Position + Name + Dealer D */}
          <div className="flex items-center gap-1">
            <span
              className="rounded-full px-1.5 py-0.5 text-[9.5px] font-extrabold leading-none"
              style={{
                background: `color-mix(in srgb, ${posColor} 26%, transparent)`,
                color: posColor,
              }}
            >
              {player.position}
            </span>
            <span
              className="truncate font-semibold"
              style={{
                fontSize: player.isHero ? 12 : 11,
                color: player.isHero ? 'rgb(240, 199, 112)' : '#FFFFFF',
              }}
            >
              {player.name}
            </span>
            {player.isHuman && !player.isConnected && (
              <WifiOff size={10} className="shrink-0 text-amber-400" />
            )}
            <div className="flex-1" />
            {isButton && (
              <motion.span
                initial={{ scale: 0.4, opacity: 0 }}
                animate={{ scale: 1, opacity: 1 }}
                className="flex h-[17px] w-[17px] shrink-0 items-center justify-center rounded-full text-[9.5px] font-black text-black shadow"
                style={{
                  background: 'linear-gradient(135deg, rgb(245, 209, 122), rgb(199, 143, 41))',
                  border: '0.7px solid rgba(255,255,255,0.5)',
                }}
              >
                D
              </motion.span>
            )}
          </div>

          {/* Row 2: Chips + Buy-Ins */}
          <div className="mt-0.5 flex items-baseline gap-1.5">
            <span
              className="font-mono-num font-bold text-white"
              style={{ fontSize: player.isHero ? 13 : 11.5 }}
            >
              {PokerCurrency.formatChips(player.chips)}
            </span>
            <span
              className="font-mono-num text-[9.5px] font-semibold"
              style={{ color: 'rgb(224, 191, 112)' }}
            >
              {PokerCurrency.formatBuyIns(player.chips)}
            </span>
          </div>

          {/* Row 3: Archetype / HUMAN + HUD */}
          {!isLocalViewer && (showArchetype || showHud || player.isHuman) && (
            <div className="mt-0.5 flex items-center gap-1">
              {player.isHuman ? (
                <span
                  className="rounded px-1 py-0.5 text-[8.5px] font-bold leading-none"
                  style={{
                    background: 'rgba(46, 199, 125, 0.24)',
                    color: 'rgb(71, 224, 148)',
                  }}
                >
                  HUMAN
                </span>
              ) : (
                showArchetype &&
                player.archetype && (
                  <span
                    className="rounded px-1 py-0.5 text-[8.5px] font-bold leading-none"
                    style={{
                      background: `color-mix(in srgb, ${archetypeColor(player.archetype)} 22%, transparent)`,
                      color: archetypeColor(player.archetype),
                    }}
                  >
                    {archetypeShortTag(player.archetype)}
                  </span>
                )
              )}
              {showHud && player.hud.handsPlayed > 0 && (
                <>
                  <span className="font-mono-num text-[8.5px] text-white/60">
                    V/P {vpip}/{pfr}
                  </span>
                  {player.hud.handsPlayed >= 2 && (
                    <span className="font-mono-num text-[8.5px] font-bold text-emerald-400">
                      W {winRate}%
                    </span>
                  )}
                </>
              )}
              {canClickToSit && (
                <span className="ml-auto rounded bg-emerald-500/20 px-1 text-[8px] font-bold text-emerald-300">
                  + Ngồi
                </span>
              )}
            </div>
          )}
        </div>

        {/* Turn timer progress strip for human active turn */}
        {isCurrentActor && player.isHuman && turnDeadlineMs && (
          <div className="h-[3px] w-full overflow-hidden rounded-b-[10px] bg-black/50">
            <div
              className="h-full transition-[width] duration-100"
              style={{
                width: `${timerPct}%`,
                background:
                  timerPct < 25 ? 'var(--casino-danger)' : 'rgb(245, 204, 92)',
              }}
            />
          </div>
        )}

        {/* Floating RAISER / ALL-IN badge */}
        <AnimatePresence>
          {!player.isFolded && (player.isAllIn || isCurrentRaiser) && (
            <motion.div
              initial={{ scale: 0.7, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.7, opacity: 0 }}
              className="absolute -right-1.5 -top-2.5 flex items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[8.5px] font-black text-white shadow"
              style={{
                background: player.isAllIn ? 'var(--casino-danger)' : 'rgb(245, 122, 20)',
                border: '0.8px solid rgba(255,255,255,0.38)',
              }}
            >
              {player.isAllIn ? <Flame size={9} /> : <ArrowUpCircle size={9} />}
              <span>{player.isAllIn ? 'ALL-IN' : 'RAISER'}</span>
            </motion.div>
          )}
        </AnimatePresence>
      </motion.div>

      {/* Thinking pulse OR Action badge */}
      {isCurrentActor && !isLocalViewer ? (
        <motion.div
          animate={{ opacity: [1, 0.72, 1] }}
          transition={{ duration: 1.2, repeat: Infinity, ease: 'easeInOut' }}
          className="flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[10.5px] font-extrabold text-black shadow"
          style={{
            background: isThinkingWithAI ? 'rgb(250, 204, 71)' : 'rgb(230, 186, 97)',
            boxShadow: '0 0 8px rgba(230, 186, 97, 0.55)',
          }}
        >
          {isThinkingWithAI ? <Brain size={11} /> : <MessageCircle size={10} />}
          <span>
            {player.isHuman
              ? 'Đang chờ...'
              : isThinkingWithAI
                ? 'AI đang nghĩ...'
                : 'Đang nghĩ...'}
          </span>
        </motion.div>
      ) : player.lastAction ? (
        <motion.div
          key={`${player.lastAction.kind}-${player.lastAction.text}`}
          initial={{ scale: 0.72, opacity: 0 }}
          animate={{ scale: 1, opacity: 1 }}
          transition={{ type: 'spring', stiffness: 360, damping: 24 }}
          className="flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[10.5px] font-extrabold uppercase text-white shadow"
          style={{
            background: actionBadgeColor(player.lastAction.kind),
            border: `0.9px solid rgba(255,255,255,${player.lastAction.kind === 'fold' ? 0.12 : 0.36})`,
          }}
        >
          <ActionKindIcon kind={player.lastAction.kind} />
          <span>{player.lastAction.text}</span>
        </motion.div>
      ) : null}

      {/* Bot drama speech bubble */}
      <AnimatePresence>
        {botDramaNote && !player.isFolded && (
          <motion.div
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0 }}
            className="max-w-[165px] truncate rounded-full bg-black/70 px-2 py-0.5 text-[9.5px] font-medium italic text-amber-200"
          >
            “{botDramaNote}”
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
};

const ActionKindIcon: React.FC<{ kind: ActionDisplayKind }> = ({ kind }) => {
  switch (kind) {
    case 'fold': return <X size={10} strokeWidth={3} />;
    case 'check': return <Minus size={10} strokeWidth={3} />;
    case 'call': return <Check size={10} strokeWidth={3} />;
    case 'bet': return <Circle size={8} fill="currentColor" />;
    case 'raise': return <ArrowUp size={10} strokeWidth={3} />;
    case 'allIn': return <Flame size={10} />;
    case 'smallBlind':
    case 'bigBlind': return <Circle size={8} />;
  }
};
