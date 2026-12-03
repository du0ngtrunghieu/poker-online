import React, { useState } from 'react';
import { motion } from 'framer-motion';
import {
  ArrowRight,
  BarChart3,
  Bolt,
  FileSearch,
  GraduationCap,
  Percent,
  Play,
  Spade,
  Sparkles,
  Users,
} from 'lucide-react';
import type {
  AppWorkspace,
  BotThinkingMode,
  CustomTrainingScenario,
  DrillMode,
  GameConfig,
  GameState,
  HandRecord,
  PersonalizedLearningPlan,
  RoomSummary,
  SessionStats,
  TableSize,
} from '../types/poker';
import { FELT_PALETTES } from '../theme/casinoTheme';
import { getL10n, PokerCurrency } from '../i18n/localization';
import { PlayingCard } from './PlayingCard';

const DRILL_LABELS: Record<DrillMode, string> = {
  standardCash: 'Cash Game Chuẩn',
  preflopFullRing: 'Luyện Preflop 8-10 Người',
  facing3Bet: 'Đối Mặt 3-Bet',
  cbetSpot: 'Luyện C-Bet & Flop',
  multiwayPot: 'Pot Nhiều Nhà (Multiway)',
  shortStack: 'Short Stack (20-35 BB)',
};

interface HomeHubProps {
  config: GameConfig;
  stats: SessionStats;
  handHistory: HandRecord[];
  plan: PersonalizedLearningPlan | null;
  activeRoom: RoomSummary | null;
  activeState: GameState | null;
  rooms: RoomSummary[];
  onQuickPlay: (opts: {
    tableSize: TableSize;
    drillMode: DrillMode;
    botThinkingMode: BotThinkingMode;
    soloPractice: boolean;
  }) => void;
  onContinueTable: () => void;
  onJoinRoom: (code: string) => void;
  onOpenWorkspace: (ws: AppWorkspace) => void;
  onOpenMultiplayer: () => void;
  onLaunchScenario: (scenario: CustomTrainingScenario) => void;
}

export const HomeHub: React.FC<HomeHubProps> = ({
  config,
  stats,
  handHistory,
  plan,
  activeRoom,
  activeState,
  rooms,
  onQuickPlay,
  onContinueTable,
  onJoinRoom,
  onOpenWorkspace,
  onOpenMultiplayer,
  onLaunchScenario,
}) => {
  const [quickTableSize, setQuickTableSize] = useState<TableSize>(config.tableSize);
  const [quickDrillMode, setQuickDrillMode] = useState<DrillMode>(config.drillMode);
  const [quickBotThinking, setQuickBotThinking] = useState<BotThinkingMode>(config.botThinkingMode);

  const l10n = getL10n(config.language);
  const palette = FELT_PALETTES[config.tableConcept];
  const heroWinRate =
    stats.heroHud.handsPlayed > 0
      ? Math.round((stats.heroHud.handsWon / stats.heroHud.handsPlayed) * 100)
      : 0;
  const aiAccuracy =
    stats.decisionGrades.length > 0
      ? Math.round(
          (stats.decisionGrades.filter((g) => g.rating === 'optimal' || g.rating === 'good')
            .length /
            stats.decisionGrades.length) *
            100
        )
      : 0;

  return (
    <div className="h-full overflow-y-auto bg-[var(--casino-bg)] p-6">
      <div className="mx-auto max-w-[1220px] space-y-5">
        {/* Hero Header */}
        <div className="flex flex-wrap items-center gap-4">
          <div
            className="relative flex h-16 w-[68px] shrink-0 items-center justify-center rounded-2xl"
            style={{
              background: `linear-gradient(135deg, ${palette.feltCenter}, ${palette.feltEdge})`,
              border: `1.1px solid color-mix(in srgb, ${palette.trimAccent} 42%, transparent)`,
            }}
          >
            <div className="flex items-center -space-x-3">
              <PlayingCard
                card={{ id: 51, rank: 'Ace', suit: 'spades' }}
                fourColorDeck={config.fourColorDeck}
                width={28}
                height={40}
                deckStyle={config.cardDeckStyle}
                rotateDeg={-8}
              />
              <PlayingCard
                card={{ id: 46, rank: 'King', suit: 'hearts' }}
                fourColorDeck={config.fourColorDeck}
                width={28}
                height={40}
                highlightGold
                deckStyle={config.cardDeckStyle}
                rotateDeg={8}
              />
            </div>
          </div>

          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <h1 className="text-[22px] font-extrabold text-[var(--casino-text)]">
                {l10n.appTitle}
              </h1>
              <span className="rounded-full border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2 py-0.5 text-[11px] font-bold text-[var(--casino-gold)]">
                Web Online · Rust Microservices
              </span>
            </div>
            <p className="text-[12.5px] text-[var(--casino-text-secondary)]">
              No-Limit Hold&apos;em $5/$10 · 1 Buy-In = $1,000 (20k VND) · Chơi Online cùng bạn bè + Bot AI tự động lấp bàn
            </p>
          </div>

          <div className="flex items-center gap-4 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] px-4 py-2.5">
            <StatPill label="Số ván" value={`${stats.totalHands}`} color="var(--casino-text)" />
            <StatPill
              label="Lời / Lỗ"
              value={PokerCurrency.formatChipsAndBuyIns(stats.heroNetChips, true)}
              color={stats.heroNetChips >= 0 ? 'var(--casino-emerald)' : 'var(--casino-danger)'}
            />
            <StatPill label="Winrate" value={`${heroWinRate}%`} color="var(--casino-text)" />
            <StatPill label="Chuẩn AI" value={`${aiAccuracy}%`} color="var(--casino-gold)" />
          </div>
        </div>

        {/* Primary Play Deck */}
        <div className="space-y-3.5 rounded-[14px] border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4.5">
          {activeRoom && activeState && (
            <div
              className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-[var(--casino-surface-elevated)] p-3.5"
              style={{ border: '1px solid color-mix(in srgb, var(--casino-gold) 45%, transparent)' }}
            >
              <div>
                <div className="flex items-center gap-2 text-[13.5px] font-bold">
                  <span className="h-2 w-2 rounded-full bg-[var(--casino-emerald)] animate-pulse" />
                  <span>
                    Phòng #{activeRoom.code} ({activeRoom.name}) · Ván #{activeState.handNumber} ·{' '}
                    {activeState.street.toUpperCase()}
                  </span>
                </div>
                <div className="font-mono-num text-[11.5px] text-[var(--casino-text-secondary)]">
                  {activeRoom.humanCount} người thật · {activeRoom.botCount} Bot AI đang ngồi cùng bàn
                </div>
              </div>
              <button
                onClick={onContinueTable}
                className="flex items-center gap-1.5 rounded-[9px] px-4 py-2 text-[13px] font-bold text-black transition active:scale-95"
                style={{ background: 'var(--casino-gold)' }}
              >
                <Play size={14} fill="currentColor" />
                <span>Quay lại bàn đang chơi</span>
              </button>
            </div>
          )}

          <div className="flex flex-wrap items-end gap-3.5">
            <div className="min-w-[240px] flex-1">
              <div className="text-[17px] font-extrabold">Bàn Đấu Cash Game Online &amp; Luyện Tập</div>
              <p className="text-[12px] text-[var(--casino-text-secondary)]">
                Chế độ Online công bằng (Fair-Play): tắt hoàn toàn AI hỗ trợ, chỉ tự động fill Bot vào ghế trống khi ít người. Chọn Luyện Solo nếu muốn mở AI Coach 5 bước.
              </p>
            </div>

            <div>
              <div className="mb-1 text-[10px] font-semibold text-[var(--casino-text-muted)]">Số người</div>
              <div className="flex rounded-lg bg-[var(--casino-surface-elevated)] p-0.5">
                {(['8', '9', '10'] as TableSize[]).map((sz) => (
                  <button
                    key={sz}
                    onClick={() => setQuickTableSize(sz)}
                    className="rounded-md px-3 py-1.5 text-[11.5px] font-bold transition"
                    style={{
                      background: quickTableSize === sz ? 'var(--casino-gold)' : 'transparent',
                      color: quickTableSize === sz ? '#000' : 'var(--casino-text-secondary)',
                    }}
                  >
                    {sz} người
                  </button>
                ))}
              </div>
            </div>

            <div>
              <div className="mb-1 text-[10px] font-semibold text-[var(--casino-text-muted)]">
                Chế độ Bot AI
              </div>
              <div className="flex rounded-lg bg-[var(--casino-surface-elevated)] p-0.5">
                {(
                  [
                    ['fastHeuristic', 'Fast'],
                    ['smartHybrid', 'Smart AI'],
                    ['fullProAI', 'Pro AI'],
                  ] as Array<[BotThinkingMode, string]>
                ).map(([m, label]) => (
                  <button
                    key={m}
                    onClick={() => setQuickBotThinking(m)}
                    className="rounded-md px-2.5 py-1.5 text-[11.5px] font-bold transition"
                    style={{
                      background: quickBotThinking === m ? 'var(--casino-gold)' : 'transparent',
                      color: quickBotThinking === m ? '#000' : 'var(--casino-text-secondary)',
                    }}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </div>

            <div>
              <div className="mb-1 text-[10px] font-semibold text-[var(--casino-text-muted)]">Kịch bản</div>
              <select
                value={quickDrillMode}
                onChange={(e) => setQuickDrillMode(e.target.value as DrillMode)}
                className="rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-1.5 text-[12px] font-semibold text-[var(--casino-text)] outline-none"
              >
                {(Object.keys(DRILL_LABELS) as DrillMode[]).map((dm) => (
                  <option key={dm} value={dm}>
                    {DRILL_LABELS[dm]}
                  </option>
                ))}
              </select>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                onClick={() =>
                  onQuickPlay({
                    tableSize: quickTableSize,
                    drillMode: 'standardCash',
                    botThinkingMode: quickBotThinking,
                    soloPractice: false,
                  })
                }
                className="flex items-center gap-1.5 rounded-[10px] px-4 py-2.5 text-[13px] font-bold text-black transition active:scale-95"
                style={{
                  background: 'var(--casino-emerald)',
                }}
              >
                <Spade size={14} fill="currentColor" />
                <span>Vào Bàn Online (Không AI)</span>
              </button>

              <button
                onClick={() =>
                  onQuickPlay({
                    tableSize: quickTableSize,
                    drillMode: quickDrillMode,
                    botThinkingMode: quickBotThinking,
                    soloPractice: true,
                  })
                }
                className="flex items-center gap-1.5 rounded-[10px] px-3.5 py-2.5 text-[12.5px] font-bold transition active:scale-95"
                style={{
                  background: 'var(--casino-gold-soft)',
                  color: 'var(--casino-gold)',
                  border: '1px solid color-mix(in srgb, var(--casino-gold) 55%, transparent)',
                }}
              >
                <Sparkles size={14} />
                <span>Luyện Solo (Có AI Coach)</span>
              </button>
            </div>
          </div>

          {/* Live Online Rooms Quick Strip */}
          {rooms.length > 0 && (
            <div className="border-t border-[var(--casino-border)] pt-3">
              <div className="mb-2 flex items-center justify-between text-[11.5px]">
                <span className="font-bold text-[var(--casino-gold)]">
                  Sảnh Phòng Online Đang Mở (Tự động fill Bot khi thiếu người)
                </span>
                <button
                  onClick={onOpenMultiplayer}
                  className="font-semibold text-[var(--casino-info)] hover:underline"
                >
                  Tạo phòng riêng / Xem tất cả →
                </button>
              </div>
              <div className="grid grid-cols-1 gap-2 md:grid-cols-3">
                {rooms.slice(0, 3).map((r) => (
                  <button
                    key={r.code}
                    onClick={() => onJoinRoom(r.code)}
                    className="flex items-center justify-between rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-3 py-2 text-left transition hover:border-[var(--casino-gold)]/60"
                  >
                    <div className="min-w-0">
                      <div className="truncate text-[12.5px] font-bold">{r.name}</div>
                      <div className="font-mono-num text-[10.5px] text-[var(--casino-text-secondary)]">
                        #{r.code} · {r.humanCount} người · {r.botCount} Bot · {r.tableSize}-Max
                      </div>
                    </div>
                    <span className="ml-2 shrink-0 rounded-lg bg-[var(--casino-emerald)] px-2.5 py-1 text-[11px] font-extrabold text-black">
                      Vào bàn
                    </span>
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* 4 Modern Tool Cards */}
        <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
          <ToolCard
            icon={<GraduationCap size={17} />}
            badge={`${stats.completedLessonIds.length}/7 bài`}
            title="Học & Luyện Drills"
            subtitle={
              plan?.recommendedLessons[0]?.title ??
              '7 chuyên đề Full-Ring kèm tình huống thực hành ngay trên bàn thật.'
            }
            actionTitle="Mở Học Viện"
            onClick={() => onOpenWorkspace('academy')}
          />
          <ToolCard
            icon={<FileSearch size={17} />}
            badge={`${handHistory.length} ván`}
            title="AI Hand Review"
            subtitle="Chấm điểm EV 20–100 từng street, chỉ ra Action Tốt/Xấu & luyện lại tình huống."
            actionTitle="Mở Hand Review"
            onClick={() => onOpenWorkspace('review')}
          />
          <ToolCard
            icon={<Percent size={17} />}
            badge="Monte Carlo"
            title="Equity Calculator"
            subtitle="Tính xác suất thắng 4,000 mẫu, Outs (quy tắc 2-4) & EV Call đối mặt các range."
            actionTitle="Tính Equity"
            onClick={() => onOpenWorkspace('equity')}
          />
          <ToolCard
            icon={<Users size={17} />}
            badge="WebSocket Online"
            title="Nhiều Người Chơi"
            subtitle="Tạo phòng có mã PIN, gửi link mời bạn bè — thiếu ghế có Bot AI ngồi cùng."
            actionTitle="Mở Phòng Chơi"
            onClick={onOpenMultiplayer}
          />
        </div>

        {/* Bottom Insights Row */}
        <div className="grid grid-cols-1 gap-3.5 lg:grid-cols-2">
          {/* Winrate Leaderboard */}
          <div className="space-y-2.5 rounded-[14px] border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
            <div className="flex items-center justify-between">
              <span className="flex items-center gap-1.5 text-[14px] font-bold">
                <BarChart3 size={15} className="text-[var(--casino-gold)]" />
                Lịch Sử Winrate (Bạn &amp; Các Bot)
              </span>
              <span className="font-mono-num text-[10.5px] text-[var(--casino-text-muted)]">
                1 BI = $1,000
              </span>
            </div>

            {stats.playerWinrates.length === 0 ? (
              <p className="py-4 text-[12px] text-[var(--casino-text-secondary)]">
                Chơi một vài ván để hệ thống thống kê Winrate %, VPIP/PFR và số Buy-In của bạn và từng Bot.
              </p>
            ) : (
              <div className="space-y-1.5">
                {stats.playerWinrates.slice(0, 6).map((rec) => {
                  const pct =
                    rec.handsPlayed > 0 ? Math.round((rec.handsWon / rec.handsPlayed) * 100) : 0;
                  return (
                    <div
                      key={rec.id}
                      className="flex items-center gap-2 rounded-[7px] px-2.5 py-1.5"
                      style={{
                        background: rec.isHero
                          ? 'var(--casino-gold-soft)'
                          : 'var(--casino-surface-elevated)',
                      }}
                    >
                      <span
                        className="w-[52px] rounded-full px-1.5 py-0.5 text-center text-[9px] font-extrabold"
                        style={{
                          background: rec.isHero
                            ? 'var(--casino-gold-soft)'
                            : 'var(--casino-surface)',
                          color: rec.isHero
                            ? 'var(--casino-gold)'
                            : 'var(--casino-text-secondary)',
                        }}
                      >
                        {rec.archetypeTag}
                      </span>
                      <span
                        className={`flex-1 truncate text-[11.5px] ${
                          rec.isHero ? 'font-bold text-[var(--casino-gold)]' : 'font-medium'
                        }`}
                      >
                        {rec.name}
                      </span>
                      <span className="font-mono-num w-24 text-right text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                        {rec.handsWon}/{rec.handsPlayed} ({pct}%)
                      </span>
                      <span
                        className="font-mono-num w-18 text-right text-[11px] font-bold"
                        style={{
                          color:
                            rec.netChips > 0
                              ? 'var(--casino-emerald)'
                              : rec.netChips < 0
                                ? 'var(--casino-danger)'
                                : 'var(--casino-text-secondary)',
                        }}
                      >
                        {PokerCurrency.formatBuyIns(rec.netChips, true)}
                      </span>
                    </div>
                  );
                })}
              </div>
            )}
          </div>

          {/* Personalized AI Suggestion */}
          <div className="space-y-2.5 rounded-[14px] border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4">
            <div className="flex items-center gap-1.5 text-[14px] font-bold">
              <Sparkles size={15} className="text-[var(--casino-gold)]" />
              Đề Xuất Luyện Tập Từ Lịch Sử
            </div>
            <div className="text-[13px] font-bold text-[var(--casino-gold)]">
              {plan?.headline ?? 'Lộ Trình Full-Ring $5/$10'}
            </div>
            <p className="text-[11.5px] text-[var(--casino-text-secondary)]">
              {plan?.summary ?? 'Luyện kỷ luật vị trí, Pot Odds và chiến thuật C-Bet mặt khô.'}
            </p>
            {plan?.suggestedScenarios[0] && (
              <div className="space-y-1.5 rounded-[9px] bg-[var(--casino-surface-elevated)] p-2.5">
                <div className="text-[12.5px] font-bold">{plan.suggestedScenarios[0].title}</div>
                <p className="text-[11px] text-[var(--casino-text-secondary)]">
                  {plan.suggestedScenarios[0].coachGoal}
                </p>
                <button
                  onClick={() => onLaunchScenario(plan.suggestedScenarios[0])}
                  className="flex items-center gap-1 rounded-lg px-3 py-1.5 text-[11.5px] font-bold text-black active:scale-95"
                  style={{ background: 'var(--casino-gold)' }}
                >
                  <Bolt size={12} />
                  <span>Luyện Thế Bài Này</span>
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

const StatPill: React.FC<{ label: string; value: string; color: string }> = ({
  label,
  value,
  color,
}) => (
  <div className="text-right leading-tight">
    <div className="text-[9.5px] font-semibold text-[var(--casino-text-muted)]">{label}</div>
    <div className="font-mono-num text-[12px] font-bold" style={{ color }}>
      {value}
    </div>
  </div>
);

const ToolCard: React.FC<{
  icon: React.ReactNode;
  badge: string;
  title: string;
  subtitle: string;
  actionTitle: string;
  onClick: () => void;
}> = ({ icon, badge, title, subtitle, actionTitle, onClick }) => (
  <motion.button
    whileHover={{ y: -3, scale: 1.016 }}
    whileTap={{ scale: 0.97 }}
    transition={{ type: 'spring', stiffness: 320, damping: 24 }}
    onClick={onClick}
    className="flex min-h-[172px] flex-col items-start rounded-[13px] border border-[var(--casino-border)] bg-[var(--casino-surface)] p-4 text-left shadow-sm hover:border-[var(--casino-gold)]/55 hover:shadow-lg"
  >
    <div className="mb-2.5 flex w-full items-center justify-between">
      <div className="flex h-8.5 w-8.5 items-center justify-center rounded-[9px] bg-[var(--casino-surface-elevated)] text-[var(--casino-gold)]">
        {icon}
      </div>
      <span className="font-mono-num text-[10px] font-semibold text-[var(--casino-text-muted)]">
        {badge}
      </span>
    </div>
    <div className="text-[15px] font-bold text-[var(--casino-text)]">{title}</div>
    <p className="mt-1 line-clamp-3 text-[11.5px] text-[var(--casino-text-secondary)]">
      {subtitle}
    </p>
    <div className="mt-auto flex items-center gap-1 pt-3 text-[11.5px] font-bold text-[var(--casino-gold)]">
      <span>{actionTitle}</span>
      <ArrowRight size={12} />
    </div>
  </motion.button>
);
