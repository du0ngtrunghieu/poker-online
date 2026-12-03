import React, { useState } from 'react';
import { motion } from 'framer-motion';
import { Crown, Shield, Sparkles } from 'lucide-react';
import type { Card, CardDeckStyle, Suit } from '../types/poker';
import { obsidianSuitColor, rankDisplayFace, suitColor } from '../theme/casinoTheme';

/** Exact vector Bézier suit paths ported 1:1 from macOS `CustomSuitShape` in PlayingCardView.swift */
export const CustomSuitSvg: React.FC<{ suit: Suit; color: string; size: number }> = ({
  suit,
  color,
  size,
}) => {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 100 100"
      fill={color}
      className="shrink-0 select-none"
      aria-hidden="true"
    >
      {suit === 'diamonds' && (
        <path d="M50 4 Q68 30 92 50 Q68 70 50 96 Q32 70 8 50 Q32 30 50 4 Z" />
      )}
      {suit === 'hearts' && (
        <path d="M50 92 C16 68 6 52 6 34 C6 10 44 6 50 28 C56 6 94 10 94 34 C94 52 84 68 50 92 Z" />
      )}
      {suit === 'spades' && (
        <path d="M50 5 C72 24 93 40 93 58 C93 78 68 82 58 66 Q60 86 68 95 L32 95 Q40 86 42 66 C32 82 7 78 7 58 C7 40 28 24 50 5 Z" />
      )}
      {suit === 'clubs' && (
        <>
          <circle cx="50" cy="27" r="22.5" />
          <circle cx="27" cy="56" r="22.5" />
          <circle cx="73" cy="56" r="22.5" />
          <path d="M50 45 Q56 82 68 95 L32 95 Q44 82 50 45 Z" />
        </>
      )}
    </svg>
  );
};

interface PlayingCardProps {
  card: Card | null;
  faceDown?: boolean;
  fourColorDeck?: boolean;
  width?: number;
  height?: number;
  highlightGold?: boolean;
  isHighlightedHit?: boolean;
  isDimmed?: boolean;
  deckStyle?: CardDeckStyle;
  interactiveHover?: boolean;
  rotateDeg?: number;
}

export const PlayingCard: React.FC<PlayingCardProps> = ({
  card,
  faceDown = false,
  fourColorDeck = true,
  width = 54,
  height = 76,
  highlightGold = false,
  isHighlightedHit = false,
  isDimmed = false,
  deckStyle = 'royalVelvet',
  interactiveHover = false,
  rotateDeg = 0,
}) => {
  const [hovered, setHovered] = useState(false);
  const isShowingBack = faceDown || !card;
  const cornerRadius = Math.max(5, width * 0.145);
  const yOffset = highlightGold ? -7 : isHighlightedHit ? -5 : interactiveHover && hovered ? -4 : 0;
  const scale = highlightGold ? 1.06 : isHighlightedHit ? 1.04 : interactiveHover && hovered ? 1.06 : 1.0;

  const boxShadow = highlightGold
    ? '0 5px 14px rgba(217, 177, 95, 0.78)'
    : isHighlightedHit
      ? '0 5px 12px rgba(46, 199, 125, 0.65)'
      : interactiveHover && hovered
        ? '0 5px 12px rgba(0, 0, 0, 0.58)'
        : '0 2px 6px rgba(0, 0, 0, 0.44)';

  return (
    <motion.div
      onMouseEnter={() => interactiveHover && setHovered(true)}
      onMouseLeave={() => interactiveHover && setHovered(false)}
      animate={{
        y: yOffset,
        scale,
        rotate: rotateDeg,
        opacity: isDimmed ? 0.44 : 1,
        filter: isDimmed ? 'saturate(0.65)' : 'saturate(1)',
      }}
      transition={{ type: 'spring', stiffness: 320, damping: 24 }}
      style={{
        width,
        height,
        perspective: 620,
        borderRadius: cornerRadius,
        boxShadow,
      }}
      className="relative shrink-0 select-none"
    >
      <motion.div
        animate={{ rotateY: isShowingBack ? 180 : 0 }}
        transition={{ type: 'spring', stiffness: 250, damping: 24 }}
        style={{
          width: '100%',
          height: '100%',
          transformStyle: 'preserve-3d',
          position: 'relative',
        }}
      >
        {/* Front Face */}
        <div
          style={{
            position: 'absolute',
            inset: 0,
            backfaceVisibility: 'hidden',
            WebkitBackfaceVisibility: 'hidden',
            borderRadius: cornerRadius,
          }}
        >
          {card && (
            <CardFrontArtwork
              card={card}
              fourColorDeck={fourColorDeck}
              width={width}
              height={height}
              highlightGold={highlightGold}
              isHighlightedHit={isHighlightedHit}
              deckStyle={deckStyle}
              cornerRadius={cornerRadius}
            />
          )}
        </div>

        {/* Back Face */}
        <div
          style={{
            position: 'absolute',
            inset: 0,
            backfaceVisibility: 'hidden',
            WebkitBackfaceVisibility: 'hidden',
            transform: 'rotateY(180deg)',
            borderRadius: cornerRadius,
          }}
        >
          <CardBackArtwork
            width={width}
            height={height}
            deckStyle={deckStyle}
            cornerRadius={cornerRadius}
            highlightGold={highlightGold}
          />
        </div>
      </motion.div>
    </motion.div>
  );
};

const CardBackArtwork: React.FC<{
  width: number;
  height: number;
  deckStyle: CardDeckStyle;
  cornerRadius: number;
  highlightGold: boolean;
}> = ({ width, height, deckStyle, cornerRadius, highlightGold }) => {
  const bg =
    deckStyle === 'royalVelvet'
      ? 'linear-gradient(135deg, rgb(20, 66, 51), rgb(8, 28, 23))'
      : deckStyle === 'obsidianGold'
        ? 'linear-gradient(135deg, rgb(28, 31, 41), rgb(10, 13, 18))'
        : 'linear-gradient(135deg, rgb(26, 51, 92), rgb(13, 23, 46))';

  const foil =
    deckStyle === 'royalVelvet'
      ? 'rgb(227, 186, 99)'
      : deckStyle === 'obsidianGold'
        ? 'rgb(240, 194, 107)'
        : 'rgb(209, 219, 235)';

  const inset = Math.max(2.5, width * 0.085);
  const patternId = `lattice-${deckStyle}-${Math.round(width)}`;
  const step = Math.max(5.5, width * 0.16);

  return (
    <div
      style={{
        width,
        height,
        borderRadius: cornerRadius,
        background: bg,
        border: `${highlightGold ? 2.4 : 0.9}px solid ${highlightGold ? 'var(--casino-gold)' : 'rgba(255,255,255,0.24)'}`,
      }}
      className="relative overflow-hidden"
    >
      {/* Fine guilloché diamond lattice */}
      <svg
        className="absolute"
        style={{
          inset,
          width: width - inset * 2,
          height: height - inset * 2,
          borderRadius: Math.max(3, cornerRadius * 0.72),
          border: `0.9px solid ${foil}`,
          opacity: 0.85,
        }}
      >
        <defs>
          <pattern id={patternId} width={step} height={step} patternUnits="userSpaceOnUse">
            <path
              d={`M 0 0 L ${step} ${step} M ${step} 0 L 0 ${step}`}
              stroke={foil}
              strokeOpacity="0.22"
              strokeWidth="0.65"
            />
          </pattern>
        </defs>
        <rect width="100%" height="100%" fill={`url(#${patternId})`} />
      </svg>

      {/* Center spade crest medallion */}
      <div
        className="absolute left-1/2 top-1/2 flex -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full"
        style={{
          width: width * 0.44,
          height: width * 0.44,
          background: 'rgba(227, 186, 99, 0.10)',
          border: `0.8px solid ${foil}`,
        }}
      >
        <CustomSuitSvg suit="spades" color={foil} size={width * 0.24} />
      </div>
    </div>
  );
};

const CardFrontArtwork: React.FC<{
  card: Card;
  fourColorDeck: boolean;
  width: number;
  height: number;
  highlightGold: boolean;
  isHighlightedHit: boolean;
  deckStyle: CardDeckStyle;
  cornerRadius: number;
}> = ({
  card,
  fourColorDeck,
  width,
  height,
  highlightGold,
  isHighlightedHit,
  deckStyle,
  cornerRadius,
}) => {
  const pip =
    deckStyle === 'obsidianGold'
      ? obsidianSuitColor(card.suit, fourColorDeck)
      : suitColor(card.suit, fourColorDeck);

  const bg =
    deckStyle === 'royalVelvet'
      ? 'linear-gradient(135deg, rgb(255, 253, 248), rgb(241, 235, 223))'
      : deckStyle === 'obsidianGold'
        ? 'linear-gradient(135deg, rgb(32, 40, 51), rgb(17, 21, 29))'
        : 'linear-gradient(135deg, #FFFFFF, rgb(244, 244, 244))';

  const trimColor = highlightGold
    ? 'var(--casino-gold)'
    : isHighlightedHit
      ? 'var(--casino-emerald)'
      : deckStyle === 'royalVelvet'
        ? 'rgba(194, 158, 87, 0.42)'
        : deckStyle === 'obsidianGold'
          ? 'rgba(217, 177, 95, 0.55)'
          : 'rgba(0, 0, 0, 0.20)';

  const padL = Math.max(3, width * 0.095);
  const padT = Math.max(2, width * 0.065);
  const cornerRankSize = deckStyle === 'classicTournament' ? width * 0.31 : width * 0.28;
  const cornerPipSize = width * 0.19;
  const faceText = rankDisplayFace(card.rank);
  const isCourt = card.rank === 'King' || card.rank === 'Queen' || card.rank === 'Jack';
  const crestGold = 'rgb(212, 168, 77)';

  return (
    <div
      style={{
        width,
        height,
        borderRadius: cornerRadius,
        background: bg,
        border: `${highlightGold || isHighlightedHit ? 2.4 : 0.9}px solid ${trimColor}`,
      }}
      className="relative overflow-hidden"
    >
      {/* Subtle inner royal pinstripe */}
      {deckStyle !== 'classicTournament' && width >= 40 && (
        <div
          className="pointer-events-none absolute"
          style={{
            inset: Math.max(2.5, width * 0.06),
            borderRadius: Math.max(3, cornerRadius * 0.72),
            border: `0.65px solid ${trimColor}`,
            opacity: 0.55,
          }}
        />
      )}

      {/* Centerpiece artwork */}
      <div
        className="absolute inset-0 flex items-center justify-center"
        style={{ transform: width < 48 ? `translateY(${width * 0.1}px)` : undefined }}
      >
        {card.rank === 'Ace' ? (
          <div
            className="flex items-center justify-center rounded-full"
            style={
              deckStyle !== 'classicTournament'
                ? {
                    width: width * 0.58,
                    height: width * 0.58,
                    border: `1px solid ${pip}`,
                    borderColor: `color-mix(in srgb, ${pip} 24%, transparent)`,
                    background: `color-mix(in srgb, ${pip} 6%, transparent)`,
                  }
                : undefined
            }
          >
            <CustomSuitSvg suit={card.suit} color={pip} size={width * 0.42} />
          </div>
        ) : isCourt && deckStyle !== 'classicTournament' ? (
          <div
            className="flex flex-col items-center justify-center gap-0.5"
            style={{
              width: width * 0.46,
              height: height * 0.42,
              borderRadius: Math.max(3, width * 0.08),
              border: `0.85px solid rgba(212, 168, 77, 0.65)`,
              background:
                deckStyle === 'obsidianGold'
                  ? `color-mix(in srgb, ${pip} 14%, transparent)`
                  : `color-mix(in srgb, ${pip} 7%, transparent)`,
            }}
          >
            {card.rank === 'King' && (
              <Crown size={Math.max(8, width * 0.19)} color={crestGold} fill={crestGold} />
            )}
            {card.rank === 'Queen' && (
              <Sparkles size={Math.max(8, width * 0.19)} color={crestGold} />
            )}
            {card.rank === 'Jack' && (
              <Shield size={Math.max(8, width * 0.19)} color={crestGold} fill={crestGold} />
            )}
            <CustomSuitSvg suit={card.suit} color={pip} size={width * 0.23} />
          </div>
        ) : (
          <CustomSuitSvg suit={card.suit} color={pip} size={width * 0.37} />
        )}
      </div>

      {/* Top-left corner index */}
      <div
        className="absolute flex flex-col items-center leading-none"
        style={{ left: padL, top: padT, color: pip }}
      >
        <span
          style={{
            fontSize: cornerRankSize,
            fontWeight: 800,
            letterSpacing: faceText === '10' ? '-0.08em' : '-0.02em',
          }}
        >
          {faceText}
        </span>
        <CustomSuitSvg suit={card.suit} color={pip} size={cornerPipSize} />
      </div>

      {/* Bottom-right inverted index on medium/board cards */}
      {width >= 48 && (
        <div
          className="absolute flex rotate-180 flex-col items-center leading-none"
          style={{ right: padL, bottom: padT, color: pip }}
        >
          <span
            style={{
              fontSize: cornerRankSize * 0.86,
              fontWeight: 800,
              letterSpacing: faceText === '10' ? '-0.08em' : '-0.02em',
            }}
          >
            {faceText}
          </span>
          <CustomSuitSvg suit={card.suit} color={pip} size={cornerPipSize * 0.86} />
        </div>
      )}
    </div>
  );
};
