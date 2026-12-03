import React, { useEffect, useState } from 'react';
import { PokerCurrency } from '../i18n/localization';

export function chipColorForAmount(amount: number): string {
  if (amount >= 300) return 'rgb(224, 56, 66)';
  if (amount >= 100) return 'rgb(242, 133, 31)';
  if (amount >= 30) return 'rgb(51, 143, 240)';
  return 'rgb(36, 179, 112)';
}

export const CasinoChipIcon: React.FC<{ amount: number; size?: number }> = ({
  amount,
  size = 13,
}) => {
  const color = chipColorForAmount(amount);
  return (
    <span
      className="relative inline-flex items-center justify-center rounded-full shrink-0"
      style={{
        width: size,
        height: size,
        background: color,
        boxShadow: '0 1px 2px rgba(0,0,0,0.58)',
      }}
    >
      <span
        className="absolute rounded-full"
        style={{
          inset: 1,
          border: '1.4px dashed rgba(255,255,255,0.88)',
        }}
      />
      <span
        className="rounded-full bg-white/90"
        style={{ width: size * 0.29, height: size * 0.29 }}
      />
    </span>
  );
};

export const CasinoChipStack: React.FC<{ amount: number }> = ({ amount }) => {
  const layers = amount >= 250 ? 3 : amount >= 60 ? 2 : 1;
  return (
    <span
      className="relative inline-flex items-end justify-center shrink-0"
      style={{ width: 14, height: 14 + (layers - 1) * 2 }}
    >
      {Array.from({ length: layers }).map((_, idx) => (
        <span
          key={idx}
          className="absolute left-0.5"
          style={{ bottom: idx * 2 }}
        >
          <CasinoChipIcon amount={amount} size={12.5} />
        </span>
      ))}
    </span>
  );
};

/** Exact parabolic chip-toss animation ported from `ChipTossFlightView` in PokerTableView.swift */
export const ChipTossFlight: React.FC<{
  start: { x: number; y: number };
  end: { x: number; y: number };
  amount: number;
  isAggressive: boolean;
  onDone: () => void;
}> = ({ start, end, amount, isAggressive, onDone }) => {
  const [progress, setProgress] = useState(0);

  useEffect(() => {
    const duration = 440;
    const t0 = performance.now();
    let raf = 0;

    const frame = (now: number) => {
      const raw = Math.min(1, (now - t0) / duration);
      // easeOut cubic
      const eased = 1 - Math.pow(1 - raw, 3);
      setProgress(eased);
      if (raw < 1) {
        raf = requestAnimationFrame(frame);
      } else {
        onDone();
      }
    };
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  }, [onDone]);

  const t = progress;
  const arcHeight = isAggressive ? 44 : 32;
  const x = start.x + (end.x - start.x) * t;
  const y = start.y + (end.y - start.y) * t - Math.sin(t * Math.PI) * arcHeight;
  const scale = 0.82 + Math.sin(t * Math.PI) * 0.4;
  const spin = t * (isAggressive ? 320 : 180);
  const opacity = t > 0.86 ? Math.max(0, 1 - (t - 0.86) / 0.14) : 1;
  const chipCount = amount >= 250 ? 4 : amount >= 80 ? 3 : amount >= 25 ? 2 : 1;

  return (
    <div
      className="pointer-events-none absolute z-30 flex items-center gap-1"
      style={{
        left: x,
        top: y,
        transform: `translate(-50%, -50%) scale(${scale})`,
        opacity,
      }}
    >
      <div
        className="relative"
        style={{
          width: 14,
          height: 14 + (chipCount - 1) * 2.5,
          transform: `rotate(${spin}deg)`,
        }}
      >
        {Array.from({ length: chipCount }).map((_, idx) => (
          <span key={idx} className="absolute left-0" style={{ bottom: idx * 2.5 }}>
            <CasinoChipIcon amount={amount} size={13} />
          </span>
        ))}
      </div>
      <span
        className="font-mono-num rounded-full px-1.5 py-0.5 text-[10px] font-black text-white shadow"
        style={{
          background: isAggressive ? 'rgb(230, 112, 20)' : 'rgba(0, 0, 0, 0.80)',
        }}
      >
        +{PokerCurrency.formatChips(amount)}
      </span>
    </div>
  );
};
