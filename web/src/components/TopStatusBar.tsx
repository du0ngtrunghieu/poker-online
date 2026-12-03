import React, { useState } from 'react';
import { motion } from 'framer-motion';
import {
  Brain,
  Check,
  Copy,
  Cpu,
  Ellipsis,
  FileSearch,
  GraduationCap,
  Home,
  Keyboard,
  MoonStar,
  Palette,
  PanelRight,
  Percent,
  PlusCircle,
  Settings,
  ShieldCheck,
  Spade,
  Sun,
  User,
  Users,
} from 'lucide-react';
import type {
  AppLanguage,
  AppWorkspace,
  BotThinkingMode,
  CardDeckStyle,
  GameConfig,
  RoomSummary,
  TableConceptTheme,
  TableSize,
  UserProfile,
} from '../types/poker';
import { DECK_STYLE_LABELS, FELT_PALETTES } from '../theme/casinoTheme';
import { getL10n, PokerCurrency } from '../i18n/localization';

interface TopStatusBarProps {
  workspace: AppWorkspace;
  onSelectWorkspace: (ws: AppWorkspace) => void;
  config: GameConfig;
  user: UserProfile | null;
  room: RoomSummary | null;
  aiSupportEnabled: boolean;
  heroChips: number;
  netChips: number;
  isSidebarVisible: boolean;
  onToggleSidebar: () => void;
  onSwitchTableSize: (size: TableSize) => void;
  onChangeBotThinking: (mode: BotThinkingMode) => void;
  onChangeConcept: (concept: TableConceptTheme) => void;
  onChangeDeckStyle: (style: CardDeckStyle) => void;
  onToggleFourColor: () => void;
  onToggleTheme: () => void;
  onChangeLanguage: (lang: AppLanguage) => void;
  onToggleCoachMode: () => void;
  onRebuy: () => void;
  onOpenMultiplayer: () => void;
  onOpenSettings: () => void;
  onOpenAuth: () => void;
}

const WORKSPACES: Array<{ id: AppWorkspace; label: string; icon: React.ReactNode }> = [
  { id: 'home', label: 'Trang chủ', icon: <Home size={11} /> },
  { id: 'table', label: 'Bàn đấu', icon: <Spade size={11} /> },
  { id: 'academy', label: 'Học viện', icon: <GraduationCap size={11} /> },
  { id: 'equity', label: 'Equity', icon: <Percent size={11} /> },
  { id: 'review', label: 'Hand Review', icon: <FileSearch size={11} /> },
];

export const TopStatusBar: React.FC<TopStatusBarProps> = ({
  workspace,
  onSelectWorkspace,
  config,
  user,
  room,
  aiSupportEnabled,
  heroChips,
  netChips,
  isSidebarVisible,
  onToggleSidebar,
  onSwitchTableSize,
  onChangeBotThinking,
  onChangeConcept,
  onChangeDeckStyle,
  onToggleFourColor,
  onToggleTheme,
  onChangeLanguage,
  onToggleCoachMode,
  onRebuy,
  onOpenMultiplayer,
  onOpenSettings,
  onOpenAuth,
}) => {
  const l10n = getL10n(config.language);
  const [openMenu, setOpenMenu] = useState<'none' | 'bot' | 'style' | 'hotkeys' | 'more'>('none');
  const [copiedInvite, setCopiedInvite] = useState(false);

  const toggleMenu = (m: typeof openMenu) => setOpenMenu((cur) => (cur === m ? 'none' : m));

  const copyInviteLink = () => {
    if (!room) return;
    const url = `${window.location.origin}/?room=${room.code}`;
    void navigator.clipboard.writeText(url);
    setCopiedInvite(true);
    setTimeout(() => setCopiedInvite(false), 1800);
  };

  return (
    <header
      className="relative z-40 flex items-center gap-2 px-3 py-1.5"
      style={{
        background: 'var(--casino-surface)',
        borderBottom: '1px solid var(--casino-border)',
      }}
    >
      {/* Brand */}
      <button
        onClick={() => onSelectWorkspace('home')}
        className="flex items-center gap-1.5 pr-1"
      >
        <Spade size={15} className="text-[var(--casino-gold)]" fill="currentColor" />
        <span className="text-[13px] font-extrabold tracking-tight text-[var(--casino-text)]">
          PokerTrainer
        </span>
      </button>

      {/* Animated Workspace Switcher */}
      <div
        className="flex items-center gap-0.5 rounded-lg p-0.5"
        style={{
          background: 'var(--casino-surface-elevated)',
          border: '0.8px solid var(--casino-border)',
        }}
      >
        {WORKSPACES.map((ws) => {
          const selected = workspace === ws.id;
          return (
            <button
              key={ws.id}
              onClick={() => onSelectWorkspace(ws.id)}
              className="relative flex items-center gap-1 rounded-[6px] px-2.5 py-1 text-[11px] font-bold transition"
              style={{ color: selected ? '#000' : 'var(--casino-text-secondary)' }}
            >
              {selected && (
                <motion.span
                  layoutId="activeWorkspacePill"
                  transition={{ type: 'spring', stiffness: 420, damping: 32 }}
                  className="absolute inset-0 rounded-[6px]"
                  style={{ background: 'var(--casino-gold)' }}
                />
              )}
              <span className="relative z-10 flex items-center gap-1">
                {ws.icon}
                <span className="hidden md:inline">{ws.label}</span>
              </span>
            </button>
          );
        })}
      </div>

      {/* Contextual Table Controls */}
      {workspace === 'table' && (
        <>
          <div className="hidden lg:flex items-center gap-0.5 rounded-[7px] bg-[var(--casino-surface-elevated)] p-0.5">
            {(['8', '9', '10'] as TableSize[]).map((sz) => {
              const active = config.tableSize === sz;
              return (
                <button
                  key={sz}
                  onClick={() => onSwitchTableSize(sz)}
                  className="rounded-[5px] px-2 py-1 text-[10.5px] font-bold transition"
                  style={{
                    background: active
                      ? 'color-mix(in srgb, var(--casino-info) 22%, transparent)'
                      : 'transparent',
                    color: active ? 'var(--casino-info)' : 'var(--casino-text-secondary)',
                  }}
                >
                  {l10n.playersCount(Number(sz))}
                </button>
              );
            })}
          </div>

          {/* Bot AI Thinking Dropdown */}
          <div className="relative hidden xl:block">
            <button
              onClick={() => toggleMenu('bot')}
              className="flex items-center gap-1 rounded-full px-2.5 py-1 text-[10.5px] font-bold"
              style={{
                background:
                  config.botThinkingMode === 'fullProAI'
                    ? 'var(--casino-gold-soft)'
                    : 'var(--casino-surface-elevated)',
                color:
                  config.botThinkingMode === 'fullProAI'
                    ? 'var(--casino-gold)'
                    : 'var(--casino-text-secondary)',
                border: '0.8px solid var(--casino-border)',
              }}
            >
              {config.botThinkingMode === 'fullProAI' ? <Brain size={11} /> : <Cpu size={11} />}
              <span>
                Bot:{' '}
                {config.botThinkingMode === 'fastHeuristic'
                  ? 'Fast'
                  : config.botThinkingMode === 'smartHybrid'
                    ? 'Smart AI'
                    : 'Pro AI'}
              </span>
            </button>
            {openMenu === 'bot' && (
              <div className="absolute left-0 top-9 w-56 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-1.5 shadow-2xl">
                {(
                  [
                    ['fastHeuristic', 'Bot Nhanh (Local)'],
                    ['smartHybrid', 'AI Cân Bằng'],
                    ['fullProAI', 'Pro AI Drama (Như người thật)'],
                  ] as Array<[BotThinkingMode, string]>
                ).map(([id, label]) => (
                  <button
                    key={id}
                    onClick={() => {
                      onChangeBotThinking(id);
                      setOpenMenu('none');
                    }}
                    className="flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
                  >
                    <span>{label}</span>
                    {config.botThinkingMode === id && <Check size={12} className="text-[var(--casino-gold)]" />}
                  </button>
                ))}
              </div>
            )}
          </div>

          {/* Live Room Code + Copy Invite Pill + Fair-Play Badge */}
          {room && (
            <div className="hidden sm:flex items-center gap-1.5">
              <button
                onClick={copyInviteLink}
                className="flex items-center gap-1.5 rounded-full border border-emerald-500/35 bg-emerald-500/12 px-2.5 py-1 text-[10.5px] font-bold text-emerald-400 transition hover:bg-emerald-500/20"
                title="Copy link mời bạn bè vào bàn này"
              >
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse" />
                <span className="font-mono-num">#{room.code}</span>
                <span className="text-[10px] opacity-80">
                  ({room.humanCount}👤+{room.botCount}🤖)
                </span>
                {copiedInvite ? <Check size={11} /> : <Copy size={11} />}
              </button>
              {!room.aiSupportEnabled && (
                <span
                  className="hidden md:flex items-center gap-1 rounded-full border border-amber-400/35 bg-amber-500/12 px-2 py-1 text-[10px] font-bold text-amber-300"
                  title="Chế độ Online Fair-Play: đã tắt hoàn toàn AI Coach & gợi ý GTO"
                >
                  <ShieldCheck size={11} />
                  <span>Fair Play · Không AI</span>
                </span>
              )}
            </div>
          )}
        </>
      )}

      <div className="flex-1" />

      {/* Stack & Session Net Pill */}
      <div
        className="hidden md:flex items-center gap-3 rounded-lg px-2.5 py-1"
        style={{
          background: 'var(--casino-surface-elevated)',
          border: '0.8px solid var(--casino-border)',
        }}
      >
        <div className="text-right leading-tight">
          <div className="text-[8.5px] text-[var(--casino-text-muted)]">{l10n.currentStack}</div>
          <div className="font-mono-num text-[11px] font-bold text-[var(--casino-text)]">
            {PokerCurrency.formatChipsAndBuyIns(heroChips)}
          </div>
        </div>
        <div className="text-right leading-tight">
          <div className="text-[8.5px] text-[var(--casino-text-muted)]">{l10n.sessionNet}</div>
          <div
            className="font-mono-num text-[11px] font-bold"
            style={{
              color:
                netChips > 0
                  ? 'var(--casino-emerald)'
                  : netChips < 0
                    ? 'var(--casino-danger)'
                    : 'var(--casino-text-secondary)',
            }}
          >
            {PokerCurrency.formatChipsAndBuyIns(netChips, true)}
          </div>
        </div>
      </div>

      {/* Style (Concept & Deck) Menu */}
      <div className="relative">
        <button
          onClick={() => toggleMenu('style')}
          className="flex h-7 items-center gap-1 rounded-[7px] bg-[var(--casino-surface-elevated)] px-2 text-[10px] font-bold text-[var(--casino-gold)]"
          style={{ border: '0.8px solid color-mix(in srgb, var(--casino-gold) 32%, transparent)' }}
          title="Đổi nhanh Concept bàn & Kiểu lá bài custom"
        >
          <Palette size={12} />
          <span className="hidden sm:inline">{DECK_STYLE_LABELS[config.cardDeckStyle].shortLabel}</span>
        </button>
        {openMenu === 'style' && (
          <div className="absolute right-0 top-9 w-60 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-2 shadow-2xl">
            <div className="px-2 py-1 text-[10px] font-bold uppercase text-[var(--casino-text-muted)]">
              Concept Bàn Đấu
            </div>
            {(Object.keys(FELT_PALETTES) as TableConceptTheme[]).map((c) => (
              <button
                key={c}
                onClick={() => onChangeConcept(c)}
                className="flex w-full items-center justify-between rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
              >
                <span>{FELT_PALETTES[c].name}</span>
                {config.tableConcept === c && <Check size={12} className="text-[var(--casino-gold)]" />}
              </button>
            ))}
            <div className="my-1 border-t border-[var(--casino-border)]" />
            <div className="px-2 py-1 text-[10px] font-bold uppercase text-[var(--casino-text-muted)]">
              Kiểu Lá Bài Custom
            </div>
            {(Object.keys(DECK_STYLE_LABELS) as CardDeckStyle[]).map((d) => (
              <button
                key={d}
                onClick={() => onChangeDeckStyle(d)}
                className="flex w-full items-center justify-between rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
              >
                <span>{DECK_STYLE_LABELS[d].name}</span>
                {config.cardDeckStyle === d && <Check size={12} className="text-[var(--casino-gold)]" />}
              </button>
            ))}
            <div className="my-1 border-t border-[var(--casino-border)]" />
            <button
              onClick={onToggleFourColor}
              className="flex w-full items-center justify-between rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
            >
              <span>Bộ bài 4 màu (♠♥♦♣)</span>
              {config.fourColorDeck && <Check size={12} className="text-[var(--casino-emerald)]" />}
            </button>
          </div>
        )}
      </div>

      {/* Hotkeys Popover */}
      {workspace === 'table' && (
        <div className="relative hidden sm:block">
          <button
            onClick={() => toggleMenu('hotkeys')}
            className="flex h-7 w-7 items-center justify-center rounded-[7px] bg-[var(--casino-surface-elevated)] text-[var(--casino-text-secondary)]"
            title="Phím tắt bàn chơi"
          >
            <Keyboard size={13} />
          </button>
          {openMenu === 'hotkeys' && (
            <div className="absolute right-0 top-9 w-72 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-3 shadow-2xl">
              <div className="mb-2 text-[13px] font-bold text-[var(--casino-gold)]">Phím Tắt Nhanh</div>
              <div className="space-y-1.5 text-[11.5px]">
                {[
                  ['F', 'Fold (Bỏ bài)'],
                  ['C', 'Check / Call (Theo)'],
                  ['R', 'Bet / Raise theo Slider'],
                  ['A', 'All-in (Tất tay)'],
                  ...(aiSupportEnabled ? [['G', 'Làm theo AI Coach']] : []),
                  ['1 – 5', 'Chọn nhanh mức Bet'],
                  ['Space', 'Ván tiếp theo / Tua nhanh'],
                ].map(([k, d]) => (
                  <div key={k} className="flex items-center gap-2">
                    <span className="font-mono-num w-14 rounded border border-[var(--casino-gold)]/45 bg-[var(--casino-surface-elevated)] px-1.5 py-0.5 text-center text-[10.5px] font-extrabold text-[var(--casino-gold)]">
                      {k}
                    </span>
                    <span>{d}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {/* Light / Dark Toggle */}
      <button
        onClick={onToggleTheme}
        className="flex h-7 w-7 items-center justify-center rounded-[7px] bg-[var(--casino-surface-elevated)] text-[var(--casino-gold)] active:scale-95"
        title="Đổi giao diện Sáng / Tối"
      >
        {config.themeMode === 'light' ? <Sun size={13} /> : <MoonStar size={13} />}
      </button>

      {/* Multiplayer Lobby Button */}
      <button
        onClick={onOpenMultiplayer}
        className="flex h-7 items-center gap-1 rounded-[7px] px-2 text-[10.5px] font-bold transition active:scale-95"
        style={{
          background: 'color-mix(in srgb, var(--casino-info) 20%, transparent)',
          color: 'var(--casino-info)',
        }}
        title="Phòng chơi Online nhiều người + Bot tự động lấp chỗ"
      >
        <Users size={12} />
        <span className="hidden sm:inline">{l10n.multiplayerButtonTitle}</span>
      </button>

      {/* More Menu (Language, Coach Mode, Rebuy, Account) */}
      <div className="relative">
        <button
          onClick={() => toggleMenu('more')}
          className="flex h-7 w-7 items-center justify-center rounded-[7px] bg-[var(--casino-surface-elevated)] text-[var(--casino-text-secondary)]"
          title="Ngôn ngữ, Chế độ Coach & Nạp chip"
        >
          <Ellipsis size={14} />
        </button>
        {openMenu === 'more' && (
          <div className="absolute right-0 top-9 w-60 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface)] p-2 shadow-2xl">
            <div className="px-2 py-1 text-[10px] font-bold uppercase text-[var(--casino-text-muted)]">
              Ngôn ngữ
            </div>
            {(
              [
                ['vi', 'VI — Tiếng Việt'],
                ['en', 'EN — English'],
                ['ja', 'JA — 日本語'],
                ['zh', 'ZH — 中文'],
              ] as Array<[AppLanguage, string]>
            ).map(([code, label]) => (
              <button
                key={code}
                onClick={() => {
                  onChangeLanguage(code);
                  setOpenMenu('none');
                }}
                className="flex w-full items-center justify-between rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
              >
                <span>{label}</span>
                {config.language === code && <Check size={12} className="text-[var(--casino-gold)]" />}
              </button>
            ))}
            <div className="my-1 border-t border-[var(--casino-border)]" />
            {aiSupportEnabled && (
              <button
                onClick={() => {
                  onToggleCoachMode();
                  setOpenMenu('none');
                }}
                className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
              >
                <GraduationCap size={13} />
                <span>
                  {config.coachMode === 'guidedLive'
                    ? 'Chuyển sang Chế độ Thi đấu'
                    : 'Bật Hướng dẫn AI Coach'}
                </span>
              </button>
            )}
            <button
              onClick={() => {
                onRebuy();
                setOpenMenu('none');
              }}
              className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-[11.5px] text-emerald-400 hover:bg-[var(--casino-surface-elevated)]"
            >
              <PlusCircle size={13} />
              <span>Nạp thêm +$1,000 (+1 BI)</span>
            </button>
            <button
              onClick={() => {
                onOpenAuth();
                setOpenMenu('none');
              }}
              className="flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-[11.5px] hover:bg-[var(--casino-surface-elevated)]"
            >
              <User size={13} />
              <span>Tài khoản ({user?.displayName ?? 'Khách'})</span>
            </button>
          </div>
        )}
      </div>

      {workspace === 'table' && (
        <button
          onClick={onToggleSidebar}
          className="flex h-7 w-7 items-center justify-center rounded-[7px] bg-[var(--casino-surface-elevated)] active:scale-95"
          style={{
            color: isSidebarVisible ? 'var(--casino-gold)' : 'var(--casino-text-secondary)',
          }}
          title={aiSupportEnabled ? 'Ẩn/hiện thanh AI Coach' : 'Ẩn/hiện Lịch sử & Sổ cái bàn'}
        >
          <PanelRight size={13} />
        </button>
      )}

      <button
        onClick={onOpenSettings}
        className="flex h-7 w-7 items-center justify-center rounded-[7px] bg-[var(--casino-surface-elevated)] text-[var(--casino-text-secondary)] active:scale-95"
        title="Cài đặt"
      >
        <Settings size={13} />
      </button>
    </header>
  );
};
