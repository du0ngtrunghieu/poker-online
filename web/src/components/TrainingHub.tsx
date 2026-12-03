import React, { useState } from 'react';
import {
  Banknote,
  CheckCircle2,
  Circle,
  GraduationCap,
  Play,
  Sparkles,
  Target,
  XCircle,
} from 'lucide-react';
import type {
  CustomTrainingScenario,
  DrillMode,
  PersonalizedLearningPlan,
  SessionStats,
} from '../types/poker';

const DRILLS: Array<{ mode: DrillMode; title: string; desc: string }> = [
  {
    mode: 'standardCash',
    title: 'Cash Game Chuẩn',
    desc: 'Chơi cash game tự nhiên bàn 8–10 người, blind $5/$10, buy-in $1,000 (1 BI = 100 BB).',
  },
  {
    mode: 'preflopFullRing',
    title: 'Luyện Preflop 8–10 Người',
    desc: 'Tăng tỷ lệ bài đáng chơi ở đầu/giữa/cuối bàn để rèn kỹ năng open, call, 3-bet full-ring.',
  },
  {
    mode: 'facing3Bet',
    title: 'Đối Mặt 3-Bet',
    desc: 'Thường xuyên đưa vào tình huống open hoặc nhận 3-bet để luyện phản ứng 4-bet/call/fold.',
  },
  {
    mode: 'cbetSpot',
    title: 'Luyện C-Bet & Flop',
    desc: 'Hero thường có bài playable để thực hành đọc mặt Flop, C-bet & check-raise.',
  },
  {
    mode: 'multiwayPot',
    title: 'Pot Nhiều Nhà (Multiway)',
    desc: 'Kịch bản bàn đông người theo vào Flop (3–5 nhà), luyện kỷ luật multiway.',
  },
  {
    mode: 'shortStack',
    title: 'Short Stack (20–35 BB)',
    desc: 'Luyện stack ngắn $200–$350 với chiến thuật push/fold & 3-bet resteal jam.',
  },
];

interface TrainingHubProps {
  stats: SessionStats;
  plan: PersonalizedLearningPlan | null;
  selectedLessonId: string;
  onSelectLesson: (id: string) => void;
  onMarkLessonCompleted: (id: string) => void;
  onLaunchScenario: (scenario: CustomTrainingScenario) => void;
  onStartDrill: (mode: DrillMode) => void;
}

export const TrainingHub: React.FC<TrainingHubProps> = ({
  stats,
  plan,
  selectedLessonId,
  onSelectLesson,
  onMarkLessonCompleted,
  onLaunchScenario,
  onStartDrill,
}) => {
  const [tab, setTab] = useState<'aiPlan' | 'lessons' | 'drills'>('aiPlan');
  const [quizChoice, setQuizChoice] = useState<number | null>(null);
  const [quizSubmitted, setQuizSubmitted] = useState(false);

  const lessons = plan?.recommendedLessons ?? [];
  const activeLesson = lessons.find((l) => l.id === selectedLessonId) ?? lessons[0];

  const leakColor = (sev: 'high' | 'medium' | 'good') =>
    sev === 'high'
      ? 'var(--casino-danger)'
      : sev === 'medium'
        ? 'var(--casino-warning)'
        : 'var(--casino-emerald)';

  return (
    <div className="flex h-full flex-col bg-[var(--casino-bg)]">
      {/* Sub-header */}
      <div
        className="flex flex-wrap items-center justify-between gap-3 px-5 py-3"
        style={{
          background: 'var(--casino-surface)',
          borderBottom: '1px solid var(--casino-border)',
        }}
      >
        <div className="flex items-center gap-2 text-[16px] font-extrabold">
          <GraduationCap size={18} className="text-[var(--casino-gold)]" />
          <span>Học Viện Poker &amp; Drills</span>
        </div>
        <div className="flex rounded-lg bg-[var(--casino-surface-elevated)] p-0.5">
          {(
            [
              ['aiPlan', 'AI Đề Xuất Cho Bạn'],
              ['lessons', `Bài Học (${lessons.length} chuyên đề)`],
              ['drills', 'Drills Thực Chiến'],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              onClick={() => setTab(id)}
              className="rounded-md px-3 py-1.5 text-[11.5px] font-bold transition"
              style={{
                background: tab === id ? 'var(--casino-gold)' : 'transparent',
                color: tab === id ? '#000' : 'var(--casino-text-secondary)',
              }}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      {/* Tab Content */}
      {tab === 'aiPlan' && plan && (
        <div className="flex-1 overflow-y-auto p-5">
          <div className="mx-auto max-w-[1160px] space-y-5">
            <div
              className="space-y-3 rounded-[14px] bg-[var(--casino-surface)] p-4"
              style={{ border: '1px solid color-mix(in srgb, var(--casino-gold) 35%, transparent)' }}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="flex items-center gap-1.5 text-[14px] font-bold text-[var(--casino-gold)]">
                  <Sparkles size={15} /> Chẩn Đoán Lối Chơi Từ Lịch Sử ({stats.totalHands} ván)
                </span>
                <button
                  onClick={() => onStartDrill(plan.recommendedDrill)}
                  className="flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-[12px] font-bold text-black"
                  style={{ background: 'var(--casino-emerald)' }}
                >
                  <Play size={13} fill="currentColor" />
                  <span>Drill Đề Xuất</span>
                </button>
              </div>
              <div className="text-[17px] font-extrabold">{plan.headline}</div>
              <p className="text-[12.5px] text-[var(--casino-text-secondary)]">{plan.summary}</p>
              <div className="grid grid-cols-1 gap-2.5 md:grid-cols-2">
                {plan.detectedLeaks.map((leak) => (
                  <div
                    key={leak.id}
                    className="space-y-1 rounded-[10px] bg-[var(--casino-surface-elevated)] p-3"
                  >
                    <div className="flex items-center gap-2">
                      <span
                        className="rounded-full px-2 py-0.5 text-[9.5px] font-bold"
                        style={{
                          background: `color-mix(in srgb, ${leakColor(leak.severity)} 18%, transparent)`,
                          color: leakColor(leak.severity),
                        }}
                      >
                        {leak.severity === 'high'
                          ? 'Ưu tiên sửa'
                          : leak.severity === 'medium'
                            ? 'Lưu ý'
                            : 'Ổn định'}
                      </span>
                      <span className="text-[12px] font-bold">{leak.title}</span>
                    </div>
                    <p className="text-[11px] text-[var(--casino-text-secondary)]">{leak.detail}</p>
                    <p className="text-[11px] font-semibold text-[var(--casino-emerald)]">
                      Cách sửa: {leak.fixTip}
                    </p>
                  </div>
                ))}
              </div>
            </div>

            <div>
              <h2 className="mb-2.5 text-[15px] font-extrabold">
                Tình Huống Luyện Tập Riêng (Đánh Ngay Trên Bàn Thật)
              </h2>
              <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                {plan.suggestedScenarios.map((sc) => (
                  <div
                    key={sc.id}
                    className="flex flex-col gap-2 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-3.5"
                  >
                    <div className="flex items-center gap-2 text-[11px]">
                      <span
                        className="rounded-full px-2 py-0.5 text-[9.5px] font-bold text-[var(--casino-gold)]"
                        style={{ background: 'var(--casino-gold-soft)' }}
                      >
                        {sc.source}
                      </span>
                      <span className="font-mono-num font-bold text-[var(--casino-info)]">
                        {sc.heroPosition} · {sc.heroCardNotations.join(' ')}
                      </span>
                      {sc.boardNotations.length > 0 && (
                        <span className="font-mono-num ml-auto text-[10.5px] text-[var(--casino-text-secondary)]">
                          {sc.boardNotations.join(' ')}
                        </span>
                      )}
                    </div>
                    <div className="text-[13.5px] font-bold">{sc.title}</div>
                    <p className="text-[11.5px] text-[var(--casino-text-secondary)]">{sc.description}</p>
                    <p className="text-[11px] font-semibold text-[var(--casino-emerald)]">
                      Mục tiêu: {sc.coachGoal}
                    </p>
                    <button
                      onClick={() => onLaunchScenario(sc)}
                      className="mt-auto flex items-center justify-center gap-1.5 rounded-lg py-2 text-[12px] font-bold text-black active:scale-95"
                      style={{ background: 'var(--casino-emerald)' }}
                    >
                      <Play size={12} fill="currentColor" /> Đánh Thử Thế Bài Này Trên Bàn
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {tab === 'lessons' && activeLesson && (
        <div className="flex min-h-0 flex-1">
          {/* Left 7 lessons */}
          <div className="w-[300px] shrink-0 space-y-2 overflow-y-auto border-r border-[var(--casino-border)] bg-[var(--casino-surface)] p-3.5">
            {lessons.map((lesson) => {
              const selected = lesson.id === activeLesson.id;
              const completed = stats.completedLessonIds.includes(lesson.id);
              return (
                <button
                  key={lesson.id}
                  onClick={() => {
                    onSelectLesson(lesson.id);
                    setQuizChoice(null);
                    setQuizSubmitted(false);
                  }}
                  className="w-full rounded-[10px] p-2.5 text-left transition"
                  style={{
                    background: selected ? 'var(--casino-gold-soft)' : 'var(--casino-surface-elevated)',
                    border: `${selected ? 1.5 : 1}px solid ${selected ? 'var(--casino-gold)' : 'var(--casino-border)'}`,
                  }}
                >
                  <div className="flex items-center justify-between text-[9.5px] font-bold">
                    <span className="text-[var(--casino-gold)]">{lesson.category}</span>
                    {completed ? (
                      <CheckCircle2 size={13} className="text-[var(--casino-emerald)]" />
                    ) : (
                      <span className="text-[var(--casino-text-muted)]">{lesson.estimatedMinutes}p</span>
                    )}
                  </div>
                  <div className="mt-1 text-[12.5px] font-bold">{lesson.title}</div>
                  <div className="text-[10px] text-[var(--casino-text-secondary)]">
                    {lesson.difficulty}
                  </div>
                </button>
              );
            })}
          </div>

          {/* Right lesson detail + quiz */}
          <div className="flex-1 overflow-y-auto p-6">
            <div className="mx-auto max-w-[820px] space-y-4">
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <div className="text-[11.5px] font-bold text-[var(--casino-gold)]">
                    {activeLesson.category} · {activeLesson.difficulty} · ~
                    {activeLesson.estimatedMinutes} phút
                  </div>
                  <h2 className="text-[20px] font-extrabold">{activeLesson.title}</h2>
                  <p className="text-[13px] text-[var(--casino-text-secondary)]">
                    {activeLesson.subtitle}
                  </p>
                </div>
                <button
                  onClick={() => onLaunchScenario(activeLesson.practiceScenario)}
                  className="flex items-center gap-1.5 rounded-lg px-3.5 py-2 text-[12px] font-bold text-black active:scale-95"
                  style={{ background: 'var(--casino-emerald)' }}
                >
                  <Play size={13} fill="currentColor" /> Vào Bàn Thực Hành Spot Này
                </button>
              </div>

              <div className="space-y-2 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
                <div className="text-[13.5px] font-bold text-[var(--casino-gold)]">
                  Nguyên Tắc Cốt Lõi
                </div>
                {activeLesson.keyTakeaways.map((pt, i) => (
                  <div key={i} className="flex items-start gap-2 text-[12.5px]">
                    <span
                      className="mt-0.5 flex h-4.5 w-4.5 shrink-0 items-center justify-center rounded-full text-[10px] font-black text-[var(--casino-gold)]"
                      style={{ background: 'var(--casino-gold-soft)' }}
                    >
                      {i + 1}
                    </span>
                    <span>{pt}</span>
                  </div>
                ))}
              </div>

              <div
                className="space-y-1.5 rounded-xl p-4"
                style={{
                  background: 'color-mix(in srgb, var(--casino-emerald) 10%, transparent)',
                  border: '1px solid color-mix(in srgb, var(--casino-emerald) 32%, transparent)',
                }}
              >
                <div className="flex items-center gap-1.5 text-[13px] font-bold text-[var(--casino-emerald)]">
                  <Banknote size={15} /> Ví Dụ Bàn $5/$10 (20k VND)
                </div>
                <p className="text-[12.5px]">{activeLesson.tableExampleVn}</p>
              </div>

              {/* Mini-Quiz */}
              <div className="space-y-2.5 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
                <div className="text-[13.5px] font-bold text-[var(--casino-info)]">
                  Kiểm Tra Nhanh (Mini-Quiz)
                </div>
                <div className="text-[13px] font-semibold">{activeLesson.quizQuestion}</div>
                <div className="space-y-2">
                  {activeLesson.quizOptions.map((opt, idx) => {
                    const isChosen = quizChoice === idx;
                    const isCorrect = idx === activeLesson.correctOptionIndex;
                    return (
                      <button
                        key={idx}
                        onClick={() => {
                          setQuizChoice(idx);
                          setQuizSubmitted(true);
                          if (isCorrect) onMarkLessonCompleted(activeLesson.id);
                        }}
                        className="flex w-full items-center gap-2 rounded-lg p-2.5 text-left text-[12px] transition"
                        style={{
                          background:
                            quizSubmitted && isCorrect
                              ? 'color-mix(in srgb, var(--casino-emerald) 14%, transparent)'
                              : 'var(--casino-surface-elevated)',
                          border: `1px solid ${
                            quizSubmitted && isCorrect
                              ? 'var(--casino-emerald)'
                              : quizSubmitted && isChosen
                                ? 'var(--casino-danger)'
                                : 'var(--casino-border)'
                          }`,
                        }}
                      >
                        {quizSubmitted ? (
                          isCorrect ? (
                            <CheckCircle2 size={15} className="shrink-0 text-[var(--casino-emerald)]" />
                          ) : isChosen ? (
                            <XCircle size={15} className="shrink-0 text-[var(--casino-danger)]" />
                          ) : (
                            <Circle size={15} className="shrink-0 text-[var(--casino-text-muted)]" />
                          )
                        ) : (
                          <Circle size={15} className="shrink-0 text-[var(--casino-info)]" />
                        )}
                        <span>{opt}</span>
                      </button>
                    );
                  })}
                </div>
                {quizSubmitted && (
                  <p
                    className="text-[12px] font-semibold"
                    style={{
                      color:
                        quizChoice === activeLesson.correctOptionIndex
                          ? 'var(--casino-emerald)'
                          : 'var(--casino-warning)',
                    }}
                  >
                    {activeLesson.quizExplanation}
                  </p>
                )}
              </div>
            </div>
          </div>
        </div>
      )}

      {tab === 'drills' && (
        <div className="flex-1 overflow-y-auto p-5">
          <div className="mx-auto max-w-[1160px] space-y-4">
            <h2 className="text-[16px] font-extrabold">6 Chế Độ Drill Chuyên Sâu ($5/$10 Full-Ring)</h2>
            <div className="grid grid-cols-1 gap-3.5 md:grid-cols-2">
              {DRILLS.map((d) => (
                <div
                  key={d.mode}
                  className="flex min-h-[145px] flex-col gap-2.5 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4"
                >
                  <div className="flex items-center gap-2 text-[15px] font-bold">
                    <Target size={15} className="text-[var(--casino-gold)]" />
                    <span>{d.title}</span>
                  </div>
                  <p className="text-[12px] text-[var(--casino-text-secondary)]">{d.desc}</p>
                  <button
                    onClick={() => onStartDrill(d.mode)}
                    className="mt-auto flex items-center justify-center gap-1.5 rounded-lg py-2 text-[12px] font-bold text-black active:scale-95"
                    style={{ background: 'var(--casino-emerald)' }}
                  >
                    <Play size={12} fill="currentColor" /> Vào Bàn Luyện Drill Này
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
