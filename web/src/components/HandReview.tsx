import React, { useEffect, useState } from 'react';
import {
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  FileSearch,
  RotateCcw,
  ShieldCheck,
  Sparkles,
} from 'lucide-react';
import type {
  CustomTrainingScenario,
  GameConfig,
  HandRecord,
  HandReviewReport,
} from '../types/poker';
import { api } from '../api/client';
import { PokerCurrency } from '../i18n/localization';
import { cardShortName, gradeBadgeText, gradeColor } from '../theme/casinoTheme';
import { PlayingCard } from './PlayingCard';
import { StreamingAIText } from './StreamingAIText';

interface HandReviewProps {
  config: GameConfig;
  handHistory: HandRecord[];
  selectedHandId: string | null;
  onSelectHandId: (id: string) => void;
  onLaunchScenario: (scenario: CustomTrainingScenario) => void;
  onOpenLesson: (lessonId: string) => void;
  onStartPlaying: () => void;
}

export const HandReview: React.FC<HandReviewProps> = ({
  config,
  handHistory,
  selectedHandId,
  onSelectHandId,
  onLaunchScenario,
  onOpenLesson,
  onStartPlaying,
}) => {
  const [filter, setFilter] = useState<'all' | 'mistakes' | 'won' | 'lost'>('all');
  const [report, setReport] = useState<HandReviewReport | null>(null);
  const [aiDeep, setAiDeep] = useState<string | null>(null);
  const [loadingAi, setLoadingAi] = useState(false);

  const filtered = handHistory.filter((rec) => {
    if (filter === 'mistakes') {
      return rec.heroGrades.some((g) =>
        ['inaccuracy', 'mistake', 'blunder'].includes(g.rating)
      );
    }
    if (filter === 'won') return rec.heroNetChips > 0;
    if (filter === 'lost') return rec.heroNetChips < 0;
    return true;
  });

  const selectedRec =
    filtered.find((h) => h.id === selectedHandId) ?? filtered[0] ?? null;

  useEffect(() => {
    if (!selectedRec) {
      setReport(null);
      return;
    }
    let cancelled = false;
    setAiDeep(null);
    api
      .reviewHand(selectedRec)
      .then((rep) => {
        if (!cancelled) setReport(rep);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [selectedRec]);

  const askDeepReview = async () => {
    if (!selectedRec || !report) return;
    setLoadingAi(true);
    try {
      const res = await api.askAi({
        question: 'Review chi tiết ván bài này theo từng street, điểm làm tốt và 1 bài học quan trọng nhất.',
        context: `Hand #${selectedRec.handNumber} | Score: ${report.overallScore}/100 | Hero ${selectedRec.heroPosition} ${selectedRec.heroCards.map(cardShortName).join(' ')} | Board: ${selectedRec.communityCards.map(cardShortName).join(' ')} | Net: ${PokerCurrency.formatChips(selectedRec.heroNetChips, true)} | ${selectedRec.summaryInsight}`,
      });
      setAiDeep(res.text);
    } finally {
      setLoadingAi(false);
    }
  };

  return (
    <div className="flex h-full bg-[var(--casino-bg)]">
      {/* Left List */}
      <div className="flex w-[310px] shrink-0 flex-col border-r border-[var(--casino-border)] bg-[var(--casino-surface)]">
        <div className="space-y-2 border-b border-[var(--casino-border)] p-3">
          <div className="text-[15px] font-extrabold">AI Hand Review ({filtered.length})</div>
          <div className="grid grid-cols-4 gap-0.5 rounded-lg bg-[var(--casino-surface-elevated)] p-0.5">
            {(
              [
                ['all', 'Tất cả'],
                ['mistakes', 'Lỗi EV'],
                ['won', 'Thắng'],
                ['lost', 'Thua'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                onClick={() => setFilter(id)}
                className="rounded-md py-1 text-[10.5px] font-bold"
                style={{
                  background: filter === id ? 'var(--casino-gold)' : 'transparent',
                  color: filter === id ? '#000' : 'var(--casino-text-secondary)',
                }}
              >
                {label}
              </button>
            ))}
          </div>
        </div>

        <div className="flex-1 space-y-1.5 overflow-y-auto p-2.5">
          {filtered.length === 0 ? (
            <div className="flex h-full flex-col items-center justify-center gap-2 text-center">
              <FileSearch size={28} className="text-[var(--casino-text-muted)]" />
              <div className="text-[12px] text-[var(--casino-text-secondary)]">
                Chưa có ván đấu nào khớp bộ lọc.
              </div>
              <button
                onClick={onStartPlaying}
                className="rounded-lg px-3 py-1.5 text-[11.5px] font-bold text-black"
                style={{ background: 'var(--casino-emerald)' }}
              >
                Vào bàn chơi ván đầu tiên
              </button>
            </div>
          ) : (
            filtered.map((rec) => {
              const active = selectedRec?.id === rec.id;
              return (
                <button
                  key={rec.id}
                  onClick={() => onSelectHandId(rec.id)}
                  className="flex w-full items-center justify-between rounded-[9px] p-2.5 text-left transition"
                  style={{
                    background: active ? 'var(--casino-gold-soft)' : 'var(--casino-surface-elevated)',
                    border: `${active ? 1.5 : 1}px solid ${active ? 'var(--casino-gold)' : 'var(--casino-border)'}`,
                  }}
                >
                  <div>
                    <div className="flex items-center gap-1.5">
                      <span className="text-[12px] font-bold text-[var(--casino-gold)]">
                        Ván #{rec.handNumber}
                      </span>
                      <span className="rounded-full bg-[var(--casino-surface)] px-1.5 py-0.5 text-[9.5px] font-bold">
                        {rec.heroPosition}
                      </span>
                      <span className="font-mono-num text-[11px] font-bold">
                        {rec.heroCards.map(cardShortName).join(' ')}
                      </span>
                    </div>
                    <div className="font-mono-num text-[10px] text-[var(--casino-text-secondary)]">
                      {rec.communityCards.length > 0
                        ? rec.communityCards.map(cardShortName).join(' ')
                        : 'Preflop'}
                    </div>
                  </div>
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
                </button>
              );
            })
          )}
        </div>
      </div>

      {/* Right Detail */}
      <div className="flex-1 overflow-y-auto p-5">
        {report ? (
          <div className="mx-auto max-w-[920px] space-y-4">
            {/* Header Summary */}
            <div className="flex flex-wrap items-start gap-4 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
              {(() => {
                const scoreColor =
                  report.overallScore >= 85
                    ? 'var(--casino-emerald)'
                    : report.overallScore >= 65
                      ? 'var(--casino-gold)'
                      : 'var(--casino-danger)';
                return (
                  <div
                    className="flex h-[72px] w-[72px] shrink-0 flex-col items-center justify-center rounded-[14px]"
                    style={{
                      background: `color-mix(in srgb, ${scoreColor} 14%, transparent)`,
                      border: `1.5px solid color-mix(in srgb, ${scoreColor} 45%, transparent)`,
                    }}
                  >
                    <span className="text-[26px] font-extrabold leading-none" style={{ color: scoreColor }}>
                      {report.overallScore}
                    </span>
                    <span className="text-[9px] font-bold text-[var(--casino-text-muted)]">ĐIỂM EV</span>
                  </div>
                );
              })()}

              <div className="min-w-0 flex-1 space-y-2">
                <div className="text-[16px] font-extrabold">{report.headline}</div>
                <div className="flex flex-wrap items-center gap-3">
                  <div className="flex items-center gap-1">
                    <span className="text-[10px] font-bold text-[var(--casino-text-muted)]">Hero</span>
                    {report.record.heroCards.map((c) => (
                      <PlayingCard
                        key={c.id}
                        card={c}
                        width={34}
                        height={48}
                        fourColorDeck={config.fourColorDeck}
                        deckStyle={config.cardDeckStyle}
                      />
                    ))}
                  </div>
                  {report.record.communityCards.length > 0 && (
                    <div className="flex items-center gap-1 border-l border-[var(--casino-border)] pl-3">
                      <span className="text-[10px] font-bold text-[var(--casino-text-muted)]">Board</span>
                      {report.record.communityCards.map((c) => (
                        <PlayingCard
                          key={c.id}
                          card={c}
                          width={34}
                          height={48}
                          fourColorDeck={config.fourColorDeck}
                          deckStyle={config.cardDeckStyle}
                        />
                      ))}
                    </div>
                  )}
                </div>
                <div className="text-[11.5px] font-semibold text-[var(--casino-gold)]">
                  {report.record.summaryInsight}
                </div>
                {report.record.deckReveal && (
                  <div className="flex items-center gap-1.5 font-mono-num text-[10px] text-emerald-400">
                    <ShieldCheck size={12} /> Provably Fair SHA-256:{' '}
                    {report.record.deckReveal.commitmentSha256}
                  </div>
                )}
              </div>

              <div className="flex flex-col gap-1.5">
                <button
                  onClick={() => onLaunchScenario(report.replayScenario)}
                  className="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-[11.5px] font-bold text-black"
                  style={{ background: 'var(--casino-emerald)' }}
                >
                  <RotateCcw size={12} /> Luyện lại thế bài
                </button>
                <button
                  onClick={() => onOpenLesson(report.suggestedLessonId)}
                  className="flex items-center gap-1.5 rounded-lg border border-[var(--casino-border)] px-3 py-1.5 text-[11.5px] font-semibold"
                >
                  <BookOpen size={12} /> Mở bài học liên quan
                </button>
              </div>
            </div>

            {/* Good vs Mistakes */}
            <div className="grid grid-cols-1 gap-3.5 md:grid-cols-2">
              <div
                className="space-y-2 rounded-xl p-4"
                style={{
                  background: 'color-mix(in srgb, var(--casino-emerald) 9%, transparent)',
                  border: '1px solid color-mix(in srgb, var(--casino-emerald) 32%, transparent)',
                }}
              >
                <div className="flex items-center gap-1.5 text-[13.5px] font-bold text-[var(--casino-emerald)]">
                  <CheckCircle2 size={15} /> Điểm Tốt (+EV)
                </div>
                {report.goodHighlights.map((l, i) => (
                  <p key={i} className="text-[12px]">
                    • {l}
                  </p>
                ))}
              </div>
              <div
                className="space-y-2 rounded-xl p-4"
                style={{
                  background: 'color-mix(in srgb, var(--casino-warning) 9%, transparent)',
                  border: '1px solid color-mix(in srgb, var(--casino-warning) 32%, transparent)',
                }}
              >
                <div className="flex items-center gap-1.5 text-[13.5px] font-bold text-[var(--casino-warning)]">
                  <AlertTriangle size={15} /> Cần Cải Thiện / Action Xấu
                </div>
                {report.mistakesToFix.map((l, i) => (
                  <p key={i} className="text-[12px]">
                    • {l}
                  </p>
                ))}
              </div>
            </div>

            {/* AI Deep Review */}
            <div
              className="space-y-2.5 rounded-xl bg-[var(--casino-surface)] p-4"
              style={{ border: '1px solid color-mix(in srgb, var(--casino-gold) 35%, transparent)' }}
            >
              <div className="flex items-center justify-between">
                <span className="flex items-center gap-1.5 text-[13.5px] font-bold text-[var(--casino-gold)]">
                  <Sparkles size={14} /> Phân Tích Chuyên Sâu Bằng AI
                </span>
                <button
                  onClick={() => void askDeepReview()}
                  disabled={loadingAi}
                  className="rounded-lg px-3 py-1 text-[11px] font-bold text-black"
                  style={{ background: 'var(--casino-gold)' }}
                >
                  {loadingAi ? 'Đang phân tích...' : aiDeep ? 'Phân tích lại' : 'Phân tích ngay'}
                </button>
              </div>
              {aiDeep ? (
                <StreamingAIText fullText={aiDeep} fontSize={12} />
              ) : (
                <p className="text-[11.5px] text-[var(--casino-text-secondary)]">
                  Nhấn &quot;Phân tích ngay&quot; để AI tổng hợp diễn biến từng street và đưa ra lời khuyên cụ thể.
                </p>
              )}
            </div>

            {/* Action Timeline */}
            <div className="space-y-1.5 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
              <div className="mb-2 text-[13.5px] font-bold">Diễn Biến &amp; Chấm Điểm Từng Nước Đi</div>
              {report.actionTimeline.map((item) => (
                <div
                  key={item.id}
                  className="flex flex-wrap items-center gap-2 border-b border-[var(--casino-border)]/40 py-1.5 text-[11.5px] last:border-none"
                >
                  <span className="font-mono-num w-14 text-[9.5px] font-bold uppercase text-[var(--casino-text-muted)]">
                    {item.event.street}
                  </span>
                  <span
                    className={
                      item.event.isHero
                        ? 'font-extrabold text-[var(--casino-gold)]'
                        : 'font-semibold'
                    }
                  >
                    {item.event.position} {item.event.playerName}:
                  </span>
                  <span className="font-mono-num text-[var(--casino-text-secondary)]">
                    {item.event.displayText} (Pot ${item.event.potAfter})
                  </span>
                  <div className="flex-1" />
                  {item.matchedGrade && (
                    <span
                      className="rounded-full px-2 py-0.5 text-[10px] font-bold"
                      style={{
                        background: `color-mix(in srgb, ${gradeColor(item.matchedGrade.rating)} 18%, transparent)`,
                        color: gradeColor(item.matchedGrade.rating),
                      }}
                    >
                      {gradeBadgeText(item.matchedGrade.rating)} (-
                      {item.matchedGrade.evLossBb.toFixed(1)} BB)
                    </span>
                  )}
                </div>
              ))}
            </div>
          </div>
        ) : (
          <div className="flex h-full flex-col items-center justify-center gap-2 text-center">
            <FileSearch size={36} className="text-[var(--casino-text-muted)]" />
            <div className="text-[15px] font-bold">Chưa có lịch sử ván đấu để phân tích</div>
            <p className="max-w-[400px] text-[12px] text-[var(--casino-text-secondary)]">
              Chơi một vài ván trên bàn đấu, AI sẽ tự động chấm điểm từng street, chỉ ra Action Tốt/Xấu và tạo tình huống sửa lỗi.
            </p>
          </div>
        )}
      </div>
    </div>
  );
};
