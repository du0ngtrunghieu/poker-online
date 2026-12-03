import React, { useEffect, useState } from 'react';
import {
  Bot,
  Check,
  Copy,
  Lock,
  Plus,
  RefreshCw,
  ShieldCheck,
  Users,
  X,
} from 'lucide-react';
import type {
  BotAggressionLevel,
  BotThinkingMode,
  GameConfig,
  RoomSummary,
  TableSize,
} from '../types/poker';
import { api } from '../api/client';

interface MultiplayerModalProps {
  open: boolean;
  onClose: () => void;
  config: GameConfig;
  activeRoom: RoomSummary | null;
  rooms: RoomSummary[];
  onRefreshRooms: () => void;
  onJoinRoom: (code: string, pin?: string, spectate?: boolean) => void;
  onRoomCreated: (room: RoomSummary, pin?: string) => void;
}

export const MultiplayerModal: React.FC<MultiplayerModalProps> = ({
  open,
  onClose,
  config,
  activeRoom,
  rooms,
  onRefreshRooms,
  onJoinRoom,
  onRoomCreated,
}) => {
  const [tab, setTab] = useState<'lobby' | 'create' | 'joinCode'>('lobby');
  const [roomName, setRoomName] = useState('Sới $5/$10 Anh Em');
  const [pin, setPin] = useState('');
  const [tableSize, setTableSize] = useState<TableSize>(config.tableSize);
  const [autoFillBots, setAutoFillBots] = useState(true);
  const [botThinking, setBotThinking] = useState<BotThinkingMode>(config.botThinkingMode);
  const [botAgg, setBotAgg] = useState<BotAggressionLevel>(config.botAggression);
  const [autoDeal, setAutoDeal] = useState(true);
  const [joinCode, setJoinCode] = useState('');
  const [joinPin, setJoinPin] = useState('');
  const [pinPromptCode, setPinPromptCode] = useState<string | null>(null);
  const [pinPromptVal, setPinPromptVal] = useState('');
  const [creating, setCreating] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (open) onRefreshRooms();
  }, [open, onRefreshRooms]);

  if (!open) return null;

  const handleCreate = async () => {
    setCreating(true);
    setErr(null);
    try {
      const created = await api.createRoom({
        name: roomName,
        pin: pin.trim() || undefined,
        tableSize,
        autoFillBots,
        drillMode: 'standardCash',
        botThinkingMode: botThinking,
        botAggression: botAgg,
        botSpeed: config.botSpeed,
        autoDealNextHand: autoDeal,
      });
      onRoomCreated(created, pin.trim() || undefined);
      onClose();
    } catch (e) {
      setErr((e as Error).message);
    } finally {
      setCreating(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-sm">
      <div className="flex max-h-[88vh] w-full max-w-[640px] flex-col overflow-hidden rounded-2xl border border-[var(--casino-border)] bg-[var(--casino-surface)] shadow-2xl">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-[var(--casino-border)] px-5 py-3.5">
          <div className="flex items-center gap-2 text-[16px] font-bold text-[var(--casino-gold)]">
            <Users size={18} />
            <span>Chơi Nhiều Người Online (8–10 Ghế · Tự Fill Bot)</span>
          </div>
          <button
            onClick={onClose}
            className="rounded-lg p-1 text-[var(--casino-text-secondary)] hover:bg-[var(--casino-surface-elevated)]"
          >
            <X size={18} />
          </button>
        </div>

        {/* Active Room Invite Banner */}
        {activeRoom && (
          <div
            className="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 text-[12px]"
            style={{ background: 'var(--casino-gold-soft)' }}
          >
            <div>
              Đang ở phòng <strong className="font-mono-num">#{activeRoom.code}</strong> —{' '}
              {activeRoom.name} ({activeRoom.humanCount} người · {activeRoom.botCount} Bot)
            </div>
            <button
              onClick={() => {
                void navigator.clipboard.writeText(
                  `${window.location.origin}/?room=${activeRoom.code}`
                );
                setCopied(true);
                setTimeout(() => setCopied(false), 1800);
              }}
              className="flex items-center gap-1 rounded-lg bg-[var(--casino-gold)] px-2.5 py-1 text-[11px] font-bold text-black"
            >
              {copied ? <Check size={12} /> : <Copy size={12} />}
              <span>{copied ? 'Đã copy link mời!' : 'Copy link mời bạn bè'}</span>
            </button>
          </div>
        )}

        {/* Tabs */}
        <div className="grid grid-cols-3 gap-1 px-5 pt-3">
          {(
            [
              ['lobby', 'Sảnh Phòng Online'],
              ['create', 'Tạo Phòng Mới'],
              ['joinCode', 'Vào Bằng Mã Phòng'],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              onClick={() => setTab(id)}
              className="rounded-lg py-1.5 text-[12px] font-bold transition"
              style={{
                background: tab === id ? 'var(--casino-gold)' : 'var(--casino-surface-elevated)',
                color: tab === id ? '#000' : 'var(--casino-text-secondary)',
              }}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="flex-1 overflow-y-auto p-5">
          {tab === 'lobby' && (
            <div className="space-y-3">
              <div
                className="flex items-center gap-2 rounded-xl border border-amber-400/30 px-3 py-2 text-[11.5px] font-semibold text-amber-300"
                style={{ background: 'color-mix(in srgb, var(--casino-gold) 10%, var(--casino-surface-elevated))' }}
              >
                <ShieldCheck size={14} className="shrink-0" />
                <span>
                  Fair Play: Mọi phòng Online tự động tắt AI Coach &amp; gợi ý GTO để đảm bảo công bằng giữa người chơi (Bot chỉ lấp ghế trống).
                </span>
              </div>
              <div className="flex items-center justify-between text-[12px] text-[var(--casino-text-secondary)]">
                <span>Chọn phòng bất kỳ — ghế trống có Bot AI tự động ngồi cùng để bạn đánh ngay!</span>
                <button
                  onClick={onRefreshRooms}
                  className="flex items-center gap-1 rounded-lg border border-[var(--casino-border)] px-2.5 py-1 text-[11px] font-semibold"
                >
                  <RefreshCw size={11} /> Làm mới
                </button>
              </div>

              {rooms.map((r) => (
                <div
                  key={r.code}
                  className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] p-3"
                >
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="text-[13.5px] font-bold">{r.name}</span>
                      <span className="font-mono-num rounded bg-[var(--casino-surface)] px-1.5 py-0.5 text-[10px] font-bold text-[var(--casino-gold)]">
                        #{r.code}
                      </span>
                      {r.isPrivate && <Lock size={12} className="text-amber-400" />}
                    </div>
                    <div className="mt-0.5 flex items-center gap-3 text-[11px] text-[var(--casino-text-secondary)]">
                      <span>{r.tableSize}-Max ($5/$10)</span>
                      <span className="text-emerald-400 font-semibold">{r.humanCount} Người thật</span>
                      <span className="flex items-center gap-1 text-amber-300">
                        <Bot size={11} /> {r.botCount} Bot AI
                      </span>
                      <span>Ván #{r.handNumber}</span>
                    </div>
                  </div>

                  {pinPromptCode === r.code ? (
                    <div className="flex items-center gap-1.5">
                      <input
                        type="password"
                        value={pinPromptVal}
                        onChange={(e) => setPinPromptVal(e.target.value)}
                        placeholder="Nhập PIN..."
                        className="w-24 rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-2 py-1 text-[11.5px]"
                      />
                      <button
                        onClick={() => {
                          onJoinRoom(r.code, pinPromptVal);
                          setPinPromptCode(null);
                          setPinPromptVal('');
                          onClose();
                        }}
                        className="rounded-lg bg-[var(--casino-emerald)] px-3 py-1 text-[11.5px] font-bold text-black"
                      >
                        Vào
                      </button>
                    </div>
                  ) : (
                    <div className="flex items-center gap-1.5">
                      <button
                        onClick={() => {
                          if (r.isPrivate) {
                            setPinPromptCode(r.code);
                          } else {
                            onJoinRoom(r.code, undefined, true);
                            onClose();
                          }
                        }}
                        className="rounded-lg border border-[var(--casino-border)] px-2.5 py-1.5 text-[11px] font-semibold"
                      >
                        Xem bàn
                      </button>
                      <button
                        onClick={() => {
                          if (r.isPrivate) {
                            setPinPromptCode(r.code);
                          } else {
                            onJoinRoom(r.code);
                            onClose();
                          }
                        }}
                        className="rounded-lg bg-[var(--casino-emerald)] px-3 py-1.5 text-[11.5px] font-extrabold text-black"
                      >
                        Vào Chơi
                      </button>
                    </div>
                  )}
                </div>
              ))}
            </div>
          )}

          {tab === 'create' && (
            <div className="space-y-3.5 text-[12.5px]">
              <div>
                <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                  Tên phòng
                </label>
                <input
                  value={roomName}
                  onChange={(e) => setRoomName(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
                />
              </div>
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                    Mã PIN khóa phòng (để trống = công khai)
                  </label>
                  <input
                    value={pin}
                    onChange={(e) => setPin(e.target.value)}
                    placeholder="VD: 1234"
                    className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
                  />
                </div>
                <div>
                  <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                    Số ghế trên bàn
                  </label>
                  <div className="mt-1 grid grid-cols-3 gap-1 rounded-lg bg-[var(--casino-surface-elevated)] p-1">
                    {(['8', '9', '10'] as TableSize[]).map((sz) => (
                      <button
                        key={sz}
                        onClick={() => setTableSize(sz)}
                        className="rounded py-1 text-[11.5px] font-bold"
                        style={{
                          background: tableSize === sz ? 'var(--casino-gold)' : 'transparent',
                          color: tableSize === sz ? '#000' : 'var(--casino-text-secondary)',
                        }}
                      >
                        {sz} ghế
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                    Chế độ Bot AI
                  </label>
                  <select
                    value={botThinking}
                    onChange={(e) => setBotThinking(e.target.value as BotThinkingMode)}
                    className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-2 text-[12px]"
                  >
                    <option value="fastHeuristic">Bot Nhanh (Local)</option>
                    <option value="smartHybrid">AI Cân Bằng (Smart AI)</option>
                    <option value="fullProAI">Pro AI Drama (Như người thật)</option>
                  </select>
                </div>
                <div>
                  <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                    Mức độ Bluff của Bot
                  </label>
                  <select
                    value={botAgg}
                    onChange={(e) => setBotAgg(e.target.value as BotAggressionLevel)}
                    className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-2.5 py-2 text-[12px]"
                  >
                    <option value="balanced">Cân bằng (GTO)</option>
                    <option value="aggressiveBluff">Hay Bluff (Thực chiến)</option>
                    <option value="maniac">Siêu hổ báo (LAG)</option>
                  </select>
                </div>
              </div>

              <label className="flex cursor-pointer items-center justify-between rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-3 py-2.5">
                <div>
                  <div className="font-bold">Tự động fill Bot khi thiếu người</div>
                  <div className="text-[11px] text-[var(--casino-text-secondary)]">
                    Ghế trống được lấp bởi 6 tính cách Bot Pro AI, tự nhường ghế ngay khi bạn bè vào bàn.
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={autoFillBots}
                  onChange={(e) => setAutoFillBots(e.target.checked)}
                  className="h-4 w-4 accent-amber-400"
                />
              </label>

              <label className="flex cursor-pointer items-center justify-between rounded-xl border border-[var(--casino-border)] bg-[var(--casino-surface-elevated)] px-3 py-2.5">
                <div>
                  <div className="font-bold">Tự động chia ván mới sau 6 giây</div>
                  <div className="text-[11px] text-[var(--casino-text-secondary)]">
                    Giúp bàn nhiều người chạy mượt mà không bị chờ.
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={autoDeal}
                  onChange={(e) => setAutoDeal(e.target.checked)}
                  className="h-4 w-4 accent-amber-400"
                />
              </label>

              {err && <div className="text-[12px] text-[var(--casino-danger)]">{err}</div>}

              <button
                onClick={() => void handleCreate()}
                disabled={creating}
                className="flex w-full items-center justify-center gap-1.5 rounded-xl py-2.5 text-[13px] font-extrabold text-black"
                style={{ background: 'var(--casino-gold)' }}
              >
                <Plus size={15} />
                <span>{creating ? 'Đang tạo phòng...' : 'Mở Phòng Online Ngay ($5/$10)'}</span>
              </button>
            </div>
          )}

          {tab === 'joinCode' && (
            <div className="space-y-3 text-[12.5px]">
              <div>
                <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                  Mã phòng (VD: SAIGON9 hoặc mã 6 ký tự bạn bè gửi)
                </label>
                <input
                  value={joinCode}
                  onChange={(e) => setJoinCode(e.target.value.toUpperCase())}
                  placeholder="SAIGON9"
                  className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2 font-mono-num uppercase"
                />
              </div>
              <div>
                <label className="text-[11px] font-semibold text-[var(--casino-text-secondary)]">
                  Mã PIN (nếu phòng có khóa)
                </label>
                <input
                  type="password"
                  value={joinPin}
                  onChange={(e) => setJoinPin(e.target.value)}
                  className="mt-1 w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
                />
              </div>
              <button
                onClick={() => {
                  if (!joinCode.trim()) return;
                  onJoinRoom(joinCode.trim(), joinPin.trim() || undefined);
                  onClose();
                }}
                disabled={!joinCode.trim()}
                className="w-full rounded-xl py-2.5 text-[13px] font-extrabold text-black disabled:opacity-45"
                style={{ background: 'var(--casino-emerald)' }}
              >
                Kết nối vào bàn ngay
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
