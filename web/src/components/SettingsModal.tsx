import React, { useEffect, useState } from 'react';
import { Trash2, X } from 'lucide-react';
import type {
  AppLanguage,
  AppThemeMode,
  BotAggressionLevel,
  BotSpeed,
  BotThinkingMode,
  CardDeckStyle,
  CoachDisplayMode,
  GameConfig,
  TableConceptTheme,
  TableSize,
} from '../types/poker';
import { DECK_STYLE_LABELS, FELT_PALETTES } from '../theme/casinoTheme';
import { PlayingCard } from './PlayingCard';

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
  config: GameConfig;
  llmSettings: { endpoint: string; model: string; apiKey: string };
  onSave: (cfg: GameConfig, llm: { endpoint: string; model: string; apiKey: string }) => void;
  onResetSession: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  onClose,
  config,
  llmSettings,
  onSave,
  onResetSession,
}) => {
  const [draft, setDraft] = useState<GameConfig>(config);
  const [llm, setLlm] = useState(llmSettings);

  useEffect(() => {
    if (open) {
      setDraft(config);
      setLlm(llmSettings);
    }
  }, [open, config, llmSettings]);

  if (!open) return null;
  const previewPalette = FELT_PALETTES[draft.tableConcept];

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-sm">
      <div className="flex max-h-[90vh] w-full max-w-[580px] flex-col overflow-hidden rounded-2xl border border-[var(--casino-border)] bg-[var(--casino-surface)] shadow-2xl">
        <div className="flex items-center justify-between border-b border-[var(--casino-border)] px-5 py-3.5">
          <span className="text-[16px] font-bold text-[var(--casino-gold)]">
            Cài Đặt Bàn Tập &amp; AI Coach
          </span>
          <button onClick={onClose} className="rounded-lg p-1 text-[var(--casino-text-secondary)]">
            <X size={18} />
          </button>
        </div>

        <div className="flex-1 space-y-4 overflow-y-auto p-5 text-[12px]">
          {/* Theme, Concept & Deck with Live 5-card Preview Strip */}
          <Section title="Giao Diện, Concept & Bài Custom">
            <Segmented
              label="Giao diện (Theme)"
              value={draft.themeMode}
              options={[
                ['dark', 'Tối (Dark)'],
                ['light', 'Sáng (Light)'],
                ['system', 'Hệ thống'],
              ]}
              onChange={(v) => setDraft({ ...draft, themeMode: v as AppThemeMode })}
            />
            <Segmented
              label="Concept mặt bàn Casino"
              value={draft.tableConcept}
              options={[
                ['monteCarloEmerald', 'Emerald'],
                ['macauCrimson', 'Crimson'],
                ['monacoMidnight', 'Midnight'],
              ]}
              onChange={(v) => setDraft({ ...draft, tableConcept: v as TableConceptTheme })}
            />
            <Segmented
              label="Bộ lá bài Custom"
              value={draft.cardDeckStyle}
              options={[
                ['royalVelvet', 'Royal'],
                ['obsidianGold', 'Obsidian'],
                ['classicTournament', 'Classic'],
              ]}
              onChange={(v) => setDraft({ ...draft, cardDeckStyle: v as CardDeckStyle })}
            />

            {/* Live custom deck + felt preview strip (exact match with SettingsSheetView.swift) */}
            <div
              className="flex items-center gap-2 rounded-[10px] p-2.5"
              style={{
                background: `linear-gradient(135deg, ${previewPalette.feltCenter}, ${previewPalette.feltEdge})`,
                border: `1px solid color-mix(in srgb, ${previewPalette.trimAccent} 45%, transparent)`,
              }}
            >
              <PlayingCard card={null} faceDown width={38} height={54} deckStyle={draft.cardDeckStyle} />
              <PlayingCard card={{ id: 51, rank: 'Ace', suit: 'spades' }} fourColorDeck={draft.fourColorDeck} width={38} height={54} deckStyle={draft.cardDeckStyle} />
              <PlayingCard card={{ id: 46, rank: 'King', suit: 'hearts' }} fourColorDeck={draft.fourColorDeck} width={38} height={54} deckStyle={draft.cardDeckStyle} />
              <PlayingCard card={{ id: 41, rank: 'Queen', suit: 'diamonds' }} fourColorDeck={draft.fourColorDeck} width={38} height={54} deckStyle={draft.cardDeckStyle} />
              <PlayingCard card={{ id: 36, rank: 'Jack', suit: 'clubs' }} fourColorDeck={draft.fourColorDeck} width={38} height={54} highlightGold deckStyle={draft.cardDeckStyle} />
              <div className="ml-auto text-right">
                <div className="text-[11px] font-bold text-white">{previewPalette.name}</div>
                <div className="text-[10px]" style={{ color: previewPalette.trimAccent }}>
                  {DECK_STYLE_LABELS[draft.cardDeckStyle].name}
                </div>
              </div>
            </div>

            <Segmented
              label="Ngôn ngữ"
              value={draft.language}
              options={[
                ['vi', 'VI'],
                ['en', 'EN'],
                ['ja', 'JA'],
                ['zh', 'ZH'],
              ]}
              onChange={(v) => setDraft({ ...draft, language: v as AppLanguage })}
            />
          </Section>

          {/* Table & Bot Params */}
          <Section title="Thông Số Bàn & Bot AI">
            <Segmented
              label="Số ghế"
              value={draft.tableSize}
              options={[
                ['8', '8 người'],
                ['9', '9 người'],
                ['10', '10 người'],
              ]}
              onChange={(v) => setDraft({ ...draft, tableSize: v as TableSize })}
            />
            <Segmented
              label="Tốc độ Bot"
              value={draft.botSpeed}
              options={[
                ['slow', 'Chậm'],
                ['normal', 'Vừa'],
                ['fast', 'Nhanh'],
                ['instant', 'Tức thì'],
              ]}
              onChange={(v) => setDraft({ ...draft, botSpeed: v as BotSpeed })}
            />
            <Segmented
              label="Trí tuệ Bot"
              value={draft.botThinkingMode}
              options={[
                ['fastHeuristic', 'Fast'],
                ['smartHybrid', 'Smart AI'],
                ['fullProAI', 'Pro AI'],
              ]}
              onChange={(v) => setDraft({ ...draft, botThinkingMode: v as BotThinkingMode })}
            />
            <Segmented
              label="Mức độ Bluff"
              value={draft.botAggression}
              options={[
                ['balanced', 'Cân bằng'],
                ['aggressiveBluff', 'Hay Bluff'],
                ['maniac', 'LAG Maniac'],
              ]}
              onChange={(v) => setDraft({ ...draft, botAggression: v as BotAggressionLevel })}
            />
          </Section>

          {/* Toggles */}
          <Section title="Trợ Lý AI & Tiện Ích">
            <Segmented
              label="Chế độ AI Coach"
              value={draft.coachMode}
              options={[
                ['guidedLive', 'Hướng dẫn từng bước'],
                ['examMode', 'Thi đấu (Chấm sau)'],
              ]}
              onChange={(v) => setDraft({ ...draft, coachMode: v as CoachDisplayMode })}
            />
            <ToggleRow label="Bộ bài 4 màu (♠ Đen · ♥ Đỏ · ♦ Xanh dương · ♣ Xanh lá)" checked={draft.fourColorDeck} onChange={(v) => setDraft({ ...draft, fourColorDeck: v })} />
            <ToggleRow label="Hiện tính cách Bot (Shark, TAG, LAG, Station, Nit, Trap)" checked={draft.showBotArchetypes} onChange={(v) => setDraft({ ...draft, showBotArchetypes: v })} />
            <ToggleRow label="Hiện chỉ số HUD (VPIP / PFR / Win%)" checked={draft.showBotHud} onChange={(v) => setDraft({ ...draft, showBotHud: v })} />
            <ToggleRow label="Lật bài Bot khi kết thúc ván" checked={draft.revealBotCardsAtEnd} onChange={(v) => setDraft({ ...draft, revealBotCardsAtEnd: v })} />
            <ToggleRow label="Tự động Rebuy cho Bot khi sắp hết chip" checked={draft.autoRebuyBots} onChange={(v) => setDraft({ ...draft, autoRebuyBots: v })} />
            <ToggleRow label="Tự động chia ván tiếp theo" checked={draft.autoDealNextHand} onChange={(v) => setDraft({ ...draft, autoDealNextHand: v })} />
            <ToggleRow label="Âm thanh chia bài & chip (WebAudio PCM)" checked={draft.soundEnabled} onChange={(v) => setDraft({ ...draft, soundEnabled: v })} />
          </Section>

          {/* Optional External HTTPS LLM Coach */}
          <Section title="AI LLM Nâng Cao (Tùy chọn — HTTPS Only, Không lưu trên server)">
            <input
              value={llm.endpoint}
              onChange={(e) => setLlm({ ...llm, endpoint: e.target.value })}
              placeholder="HTTPS Endpoint (VD: https://api.groq.com/openai/v1/chat/completions)"
              className="w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 text-[11.5px]"
            />
            <div className="grid grid-cols-2 gap-2">
              <input
                value={llm.model}
                onChange={(e) => setLlm({ ...llm, model: e.target.value })}
                placeholder="Model (VD: llama-3.3-70b-versatile)"
                className="rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 text-[11.5px]"
              />
              <input
                type="password"
                value={llm.apiKey}
                onChange={(e) => setLlm({ ...llm, apiKey: e.target.value })}
                placeholder="API Key (chỉ giữ trên RAM trình duyệt)"
                className="rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2.5 py-1.5 text-[11.5px]"
              />
            </div>
          </Section>

          <button
            onClick={() => {
              onResetSession();
              onClose();
            }}
            className="flex items-center gap-1.5 text-[12px] font-semibold text-[var(--casino-danger)] hover:underline"
          >
            <Trash2 size={13} /> Xóa lịch sử &amp; Bắt đầu sổ tiền mới
          </button>
        </div>

        <div className="flex items-center justify-end gap-2 border-t border-[var(--casino-border)] px-5 py-3">
          <button
            onClick={onClose}
            className="rounded-lg border border-[var(--casino-border)] px-4 py-1.5 text-[12px] font-semibold"
          >
            Hủy
          </button>
          <button
            onClick={() => {
              onSave(draft, llm);
              onClose();
            }}
            className="rounded-lg px-4 py-1.5 text-[12px] font-bold text-black"
            style={{ background: 'var(--casino-gold)' }}
          >
            Lưu cài đặt
          </button>
        </div>
      </div>
    </div>
  );
};

const Section: React.FC<{ title: string; children: React.ReactNode }> = ({ title, children }) => (
  <div className="space-y-2.5 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)]/45 p-3.5">
    <div className="text-[11px] font-bold uppercase tracking-wide text-[var(--casino-gold)]">
      {title}
    </div>
    {children}
  </div>
);

const Segmented: React.FC<{
  label: string;
  value: string;
  options: Array<[string, string]>;
  onChange: (val: string) => void;
}> = ({ label, value, options, onChange }) => (
  <div className="flex flex-wrap items-center justify-between gap-2">
    <span className="font-medium text-[var(--casino-text)]">{label}</span>
    <div className="flex rounded-lg bg-[var(--casino-surface-elevated)] p-0.5">
      {options.map(([v, lbl]) => (
        <button
          key={v}
          onClick={() => onChange(v)}
          className="rounded-md px-2.5 py-1 text-[11px] font-bold transition"
          style={{
            background: value === v ? 'var(--casino-gold)' : 'transparent',
            color: value === v ? '#000' : 'var(--casino-text-secondary)',
          }}
        >
          {lbl}
        </button>
      ))}
    </div>
  </div>
);

const ToggleRow: React.FC<{
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}> = ({ label, checked, onChange }) => (
  <label className="flex cursor-pointer items-center justify-between gap-2">
    <span>{label}</span>
    <input
      type="checkbox"
      checked={checked}
      onChange={(e) => onChange(e.target.checked)}
      className="h-4 w-4 accent-amber-400"
    />
  </label>
);
