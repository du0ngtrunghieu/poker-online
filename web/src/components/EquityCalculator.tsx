import React, { useEffect, useState } from 'react';
import { Loader2, RefreshCw, Sparkles } from 'lucide-react';
import type { EquityCalculationReport, GameConfig, Suit } from '../types/poker';
import { api } from '../api/client';
import { suitColor, suitSymbol } from '../theme/casinoTheme';
import { StreamingAIText } from './StreamingAIText';

const SUITS: Suit[] = ['spades', 'hearts', 'diamonds', 'clubs'];
const RANKS = ['A', 'K', 'Q', 'J', 'T', '9', '8', '7', '6', '5', '4', '3', '2'];

const PRESETS: Array<{ id: 'random100' | 'tight12' | 'tag18' | 'loose32' | 'specificHand'; label: string }> = [
  { id: 'random100', label: 'Bất kỳ 2 lá (Random 100%)' },
  { id: 'tight12', label: 'Chặt / Nit (Top 12%)' },
  { id: 'tag18', label: 'TAG Chuẩn (Top 18%)' },
  { id: 'loose32', label: 'Rộng / LAG (Top 32%)' },
  { id: 'specificHand', label: 'Bài cụ thể (2 lá Villain)' },
];

export const EquityCalculator: React.FC<{ config: GameConfig }> = ({ config }) => {
  const [target, setTarget] = useState<'hero' | 'board' | 'villain'>('hero');
  const [heroCards, setHeroCards] = useState<string[]>(['As', 'Ks']);
  const [boardCards, setBoardCards] = useState<string[]>(['Qs', '7s', '2d']);
  const [villainCards, setVillainCards] = useState<string[]>([]);
  const [preset, setPreset] = useState<'random100' | 'tight12' | 'tag18' | 'loose32' | 'specificHand'>('tag18');
  const [oppCount, setOppCount] = useState(1);
  const [potText, setPotText] = useState('120');
  const [callText, setCallText] = useState('60');
  const [report, setReport] = useState<EquityCalculationReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [aiReply, setAiReply] = useState<string | null>(null);
  const [askingAi, setAskingAi] = useState(false);

  const recompute = async () => {
    if (heroCards.length !== 2) {
      setReport(null);
      return;
    }
    setLoading(true);
    try {
      const res = await api.calcEquity({
        heroCards,
        boardCards,
        villainPreset: preset,
        villainSpecificCards: villainCards,
        opponentCount: oppCount,
        potChips: parseInt(potText, 10) || 100,
        toCallChips: parseInt(callText, 10) || 0,
        iterations: 4000,
      });
      setReport(res);
    } catch {
      // ignore
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void recompute();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [heroCards, boardCards, villainCards, preset, oppCount, potText, callText]);

  const ownerOf = (code: string) => {
    if (heroCards.includes(code)) return { label: 'H', color: 'var(--casino-emerald)' };
    if (boardCards.includes(code)) return { label: 'B', color: 'var(--casino-gold)' };
    if (villainCards.includes(code)) return { label: 'V', color: 'var(--casino-danger)' };
    return null;
  };

  const toggleCard = (code: string) => {
    if (heroCards.includes(code)) {
      setHeroCards(heroCards.filter((c) => c !== code));
      return;
    }
    if (boardCards.includes(code)) {
      setBoardCards(boardCards.filter((c) => c !== code));
      return;
    }
    if (villainCards.includes(code)) {
      setVillainCards(villainCards.filter((c) => c !== code));
      return;
    }
    if (target === 'hero') {
      setHeroCards(heroCards.length < 2 ? [...heroCards, code] : [heroCards[1], code]);
    } else if (target === 'board') {
      setBoardCards(boardCards.length < 5 ? [...boardCards, code] : [...boardCards.slice(1), code]);
    } else {
      const next = villainCards.length < 2 ? [...villainCards, code] : [villainCards[1], code];
      setVillainCards(next);
      if (next.length === 2) setPreset('specificHand');
    }
  };

  const askAi = async () => {
    if (!report) return;
    setAskingAi(true);
    try {
      const res = await api.askAi({
        question: 'Phân tích ngắn gọn Equity, Outs và kế hoạch hành động tối ưu cho spot này.',
        context: `Hero: ${heroCards.join(' ')} | Board: ${boardCards.join(' ') || 'Preflop'} | Equity: ${report.equityPct.toFixed(1)}% | Required Pot Odds: ${report.requiredPotOddsPct.toFixed(1)}% | ${report.callVerdict}`,
      });
      setAiReply(res.text);
    } finally {
      setAskingAi(false);
    }
  };

  return (
    <div className="flex h-full flex-col gap-4 overflow-y-auto bg-[var(--casino-bg)] p-5 lg:flex-row">
      {/* Left: Slots & 52-card matrix */}
      <div className="flex-1 space-y-3.5">
        <div className="space-y-3 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-[18px] font-extrabold">Equity Calculator (Monte Carlo)</h2>
              <p className="text-[11.5px] text-[var(--casino-text-secondary)]">
                Chọn ô bên dưới rồi click vào lá bài trong bảng 52 lá để đặt hoặc bỏ bài.
              </p>
            </div>
            <div className="flex gap-2">
              <button
                onClick={() => {
                  setHeroCards(['Jh', 'Th']);
                  setBoardCards(['Qh', '9c', '2h']);
                  setVillainCards(['As', 'Qd']);
                  setPreset('specificHand');
                  setPotText('150');
                  setCallText('75');
                }}
                className="rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1 text-[11px] font-semibold"
              >
                Lấy bài mẫu
              </button>
              <button
                onClick={() => {
                  setHeroCards([]);
                  setBoardCards([]);
                  setVillainCards([]);
                  setReport(null);
                  setAiReply(null);
                }}
                className="rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1 text-[11px] font-semibold"
              >
                Xóa hết
              </button>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-3">
            <SlotBox
              title={`Hero (${heroCards.length}/2)`}
              cards={heroCards}
              max={2}
              selected={target === 'hero'}
              accent="var(--casino-emerald)"
              fourColor={config.fourColorDeck}
              onClick={() => setTarget('hero')}
            />
            <SlotBox
              title={`Board (${boardCards.length}/5)`}
              cards={boardCards}
              max={5}
              selected={target === 'board'}
              accent="var(--casino-gold)"
              fourColor={config.fourColorDeck}
              onClick={() => setTarget('board')}
            />
            <SlotBox
              title={`Villain (${villainCards.length}/2)`}
              cards={villainCards}
              max={2}
              selected={target === 'villain'}
              accent="var(--casino-danger)"
              fourColor={config.fourColorDeck}
              onClick={() => setTarget('villain')}
            />
          </div>
        </div>

        {/* 52-card selector grid */}
        <div className="space-y-1.5 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
          {SUITS.map((suit) => {
            const col = suitColor(suit, config.fourColorDeck);
            return (
              <div key={suit} className="flex items-center gap-1">
                <span className="w-6 text-center text-[16px] font-bold" style={{ color: col }}>
                  {suitSymbol(suit)}
                </span>
                <div className="grid flex-1 grid-cols-13 gap-1">
                  {RANKS.map((rk) => {
                    const code = `${rk}${suit[0]}`;
                    const owner = ownerOf(code);
                    return (
                      <button
                        key={code}
                        onClick={() => toggleCard(code)}
                        className="flex h-[42px] flex-col items-center justify-center rounded-[7px] transition active:scale-95"
                        style={{
                          background: owner
                            ? `color-mix(in srgb, ${owner.color} 22%, transparent)`
                            : 'var(--casino-surface-elevated)',
                          color: owner ? owner.color : col,
                          border: `${owner ? 1.8 : 0.8}px solid ${owner ? owner.color : 'var(--casino-border)'}`,
                        }}
                      >
                        <span className="text-[12px] font-extrabold leading-none">{rk}</span>
                        <span className="text-[10px] leading-none">{suitSymbol(suit)}</span>
                      </button>
                    );
                  })}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Right: Controls + Result + AI */}
      <div className="w-full space-y-3.5 lg:w-[420px] shrink-0">
        <div className="space-y-3 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
          <div className="text-[13.5px] font-bold text-[var(--casino-gold)]">
            Thiết Lập Đối Thủ &amp; Pot
          </div>
          <select
            value={preset}
            onChange={(e) => setPreset(e.target.value as typeof preset)}
            className="w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1.5 text-[12px] text-[var(--casino-text)]"
          >
            {PRESETS.map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>

          <div className="flex items-center justify-between text-[12px]">
            <span>Số đối thủ đang tranh Pot: {oppCount}</span>
            <div className="flex items-center gap-1.5">
              <button
                onClick={() => setOppCount((v) => Math.max(1, v - 1))}
                className="h-7 w-7 rounded bg-[var(--casino-surface-elevated)] font-bold"
              >
                -
              </button>
              <span className="font-mono-num w-6 text-center font-bold">{oppCount}</span>
              <button
                onClick={() => setOppCount((v) => Math.min(8, v + 1))}
                className="h-7 w-7 rounded bg-[var(--casino-surface-elevated)] font-bold"
              >
                +
              </button>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-2.5">
            <div>
              <label className="text-[10.5px] text-[var(--casino-text-secondary)]">Pot hiện tại ($)</label>
              <input
                value={potText}
                onChange={(e) => setPotText(e.target.value)}
                className="mt-0.5 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 font-mono-num text-[12px]"
              />
            </div>
            <div>
              <label className="text-[10.5px] text-[var(--casino-text-secondary)]">Cần Call ($)</label>
              <input
                value={callText}
                onChange={(e) => setCallText(e.target.value)}
                className="mt-0.5 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 font-mono-num text-[12px]"
              />
            </div>
          </div>

          <button
            onClick={() => void recompute()}
            disabled={heroCards.length !== 2 || loading}
            className="flex w-full items-center justify-center gap-1.5 rounded-lg py-2 text-[12px] font-bold text-white disabled:opacity-45"
            style={{ background: 'var(--casino-info)' }}
          >
            {loading ? <Loader2 size={13} className="animate-spin" /> : <RefreshCw size={13} />}
            <span>Tính lại Equity (4,000 mẫu Monte Carlo)</span>
          </button>
        </div>

        {report && (
          <div className="space-y-3 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
            <div className="flex items-center justify-between">
              <span className="text-[13.5px] font-bold text-[var(--casino-gold)]">Kết Quả Equity</span>
              <span className="rounded-full bg-[var(--casino-surface-elevated)] px-2.5 py-0.5 text-[11px] font-bold">
                {report.currentHandDescription}
              </span>
            </div>
            <div className="grid grid-cols-4 gap-2">
              <EqBox label="EQUITY" value={`${report.equityPct.toFixed(1)}%`} color="var(--casino-emerald)" />
              <EqBox label="THẮNG" value={`${report.winPct.toFixed(1)}%`} color="var(--casino-info)" />
              <EqBox label="HÒA" value={`${report.tiePct.toFixed(1)}%`} color="var(--casino-gold)" />
              <EqBox label="THUA" value={`${report.losePct.toFixed(1)}%`} color="var(--casino-danger)" />
            </div>
            <div className="flex h-2.5 w-full overflow-hidden rounded-full bg-black/25">
              <div style={{ width: `${report.winPct}%`, background: 'var(--casino-emerald)' }} />
              <div style={{ width: `${report.tiePct}%`, background: 'var(--casino-gold)' }} />
              <div style={{ width: `${report.losePct}%`, background: 'var(--casino-danger)' }} />
            </div>
            <div className="text-[11.5px] text-[var(--casino-info)]">
              {report.outsCount > 0
                ? `Outs: ${report.outsCount} lá (~Quy tắc 2-4: ${Math.round(report.ruleOf2And4Pct)}%) — ${report.drawDescription}`
                : report.drawDescription}
            </div>
            <div
              className="border-t border-[var(--casino-border)] pt-2 text-[12px] font-bold"
              style={{
                color: report.evOfCallChips >= 0 ? 'var(--casino-emerald)' : 'var(--casino-warning)',
              }}
            >
              {report.callVerdict}
            </div>
          </div>
        )}

        <div
          className="space-y-2 rounded-xl bg-[var(--casino-surface)] p-4"
          style={{ border: '1px solid color-mix(in srgb, var(--casino-gold) 32%, transparent)' }}
        >
          <div className="flex items-center justify-between">
            <span className="flex items-center gap-1.5 text-[13px] font-bold text-[var(--casino-gold)]">
              <Sparkles size={14} /> AI Phân Tích Spot Này
            </span>
            <button
              onClick={() => void askAi()}
              disabled={!report || askingAi}
              className="rounded-lg px-2.5 py-1 text-[11px] font-bold text-black disabled:opacity-45"
              style={{ background: 'var(--casino-gold)' }}
            >
              {askingAi ? 'Đang gọi...' : 'Phân tích AI'}
            </button>
          </div>
          {aiReply ? (
            <StreamingAIText fullText={aiReply} fontSize={11.5} />
          ) : (
            <p className="text-[11px] text-[var(--casino-text-secondary)]">
              Bấm &quot;Phân tích AI&quot; để nhận khuyến nghị Bet/Check/Call/Raise chi tiết theo range đối thủ.
            </p>
          )}
        </div>
      </div>
    </div>
  );
};

const SlotBox: React.FC<{
  title: string;
  cards: string[];
  max: number;
  selected: boolean;
  accent: string;
  fourColor: boolean;
  onClick: () => void;
}> = ({ title, cards, max, selected, accent, fourColor, onClick }) => (
  <button
    onClick={onClick}
    className="flex flex-col items-start gap-1.5 rounded-[10px] p-2.5 text-left transition"
    style={{
      background: selected
        ? `color-mix(in srgb, ${accent} 10%, transparent)`
        : 'var(--casino-surface-elevated)',
      border: `${selected ? 1.5 : 1}px solid ${selected ? accent : 'var(--casino-border)'}`,
    }}
  >
    <div className="flex w-full items-center justify-between text-[11px] font-bold">
      <span style={{ color: selected ? accent : 'var(--casino-text-secondary)' }}>{title}</span>
      {selected && (
        <span className="text-[9.5px]" style={{ color: accent }}>
          Đang chọn
        </span>
      )}
    </div>
    <div className="flex gap-1">
      {Array.from({ length: max }).map((_, idx) => {
        const code = cards[idx];
        if (!code) {
          return (
            <span
              key={idx}
              className="flex h-10 w-[30px] items-center justify-center rounded-[5px] border border-dashed border-[var(--casino-border)] text-[11px] font-bold text-[var(--casino-text-muted)]"
            >
              ?
            </span>
          );
        }
        const suitMap: Record<string, Suit> = { s: 'spades', h: 'hearts', d: 'diamonds', c: 'clubs' };
        const st = suitMap[code[1]] ?? 'spades';
        const col = suitColor(st, fourColor);
        return (
          <span
            key={code}
            className="flex h-10 w-[30px] flex-col items-center justify-center rounded-[5px] border border-black/20 bg-white leading-none"
            style={{ color: col }}
          >
            <span className="text-[11px] font-black">{code[0]}</span>
            <span className="text-[9.5px]">{suitSymbol(st)}</span>
          </span>
        );
      })}
    </div>
  </button>
);

const EqBox: React.FC<{ label: string; value: string; color: string }> = ({
  label,
  value,
  color,
}) => (
  <div className="rounded-lg bg-[var(--casino-surface-elevated)] p-2">
    <div className="text-[9px] font-bold text-[var(--casino-text-muted)]">{label}</div>
    <div className="font-mono-num text-[13px] font-extrabold" style={{ color }}>
      {value}
    </div>
  </div>
);
