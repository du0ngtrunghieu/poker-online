import React, { useState } from 'react';
import { Shield, User, X } from 'lucide-react';
import type { UserProfile } from '../types/poker';
import { api } from '../api/client';

interface AuthModalProps {
  open: boolean;
  onClose: () => void;
  user: UserProfile | null;
  onAuthSuccess: (user: UserProfile, token: string) => void;
}

export const AuthModal: React.FC<AuthModalProps> = ({
  open,
  onClose,
  user,
  onAuthSuccess,
}) => {
  const [mode, setMode] = useState<'login' | 'register' | 'guest'>('login');
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [displayName, setDisplayName] = useState('');
  const [err, setErr] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  if (!open) return null;

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setErr(null);
    try {
      const res =
        mode === 'login'
          ? await api.login(username, password)
          : mode === 'register'
            ? await api.register(username, password, displayName || undefined)
            : await api.guest(displayName || undefined);
      onAuthSuccess(res.user, res.token);
      onClose();
    } catch (ex) {
      setErr((ex as Error).message);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-sm">
      <div className="w-full max-w-[420px] overflow-hidden rounded-2xl border border-[var(--casino-border)] bg-[var(--casino-surface)] shadow-2xl">
        <div className="flex items-center justify-between border-b border-[var(--casino-border)] px-5 py-3.5">
          <div className="flex items-center gap-2 text-[15px] font-bold text-[var(--casino-gold)]">
            <User size={16} />
            <span>Tài Khoản Người Chơi</span>
          </div>
          <button onClick={onClose} className="text-[var(--casino-text-secondary)]">
            <X size={18} />
          </button>
        </div>

        <div className="space-y-4 p-5 text-[12.5px]">
          {user && (
            <div className="rounded-xl bg-[var(--casino-surface-elevated)] p-3">
              <div className="text-[11px] text-[var(--casino-text-muted)]">Phiên hiện tại</div>
              <div className="font-bold">
                {user.displayName}{' '}
                <span className="font-mono-num text-[11px] text-[var(--casino-gold)]">
                  (@{user.username})
                </span>
              </div>
              <div className="mt-0.5 flex items-center gap-1 text-[10.5px] text-emerald-400">
                <Shield size={11} /> Argon2id + HttpOnly JWT Session
              </div>
            </div>
          )}

          <div className="grid grid-cols-3 gap-1 rounded-lg bg-[var(--casino-surface-elevated)] p-1">
            {(
              [
                ['login', 'Đăng nhập'],
                ['register', 'Đăng ký'],
                ['guest', 'Đổi tên khách'],
              ] as const
            ).map(([m, label]) => (
              <button
                key={m}
                type="button"
                onClick={() => {
                  setMode(m);
                  setErr(null);
                }}
                className="rounded py-1 text-[11px] font-bold"
                style={{
                  background: mode === m ? 'var(--casino-gold)' : 'transparent',
                  color: mode === m ? '#000' : 'var(--casino-text-secondary)',
                }}
              >
                {label}
              </button>
            ))}
          </div>

          <form onSubmit={submit} className="space-y-3">
            {mode !== 'guest' && (
              <>
                <input
                  required
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  placeholder="Tên đăng nhập (3-24 ký tự)"
                  className="w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
                />
                <input
                  required
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="Mật khẩu (tối thiểu 8 ký tự)"
                  className="w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
                />
              </>
            )}
            {mode !== 'login' && (
              <input
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
                placeholder="Tên hiển thị trên bàn Poker"
                className="w-full rounded-lg border border-[var(--casino-border)] bg-[var(--casino-input-bg)] px-3 py-2"
              />
            )}

            {err && <div className="text-[11.5px] text-[var(--casino-danger)]">{err}</div>}

            <button
              type="submit"
              disabled={loading}
              className="w-full rounded-xl py-2.5 text-[13px] font-extrabold text-black"
              style={{ background: 'var(--casino-gold)' }}
            >
              {loading
                ? 'Đang xử lý...'
                : mode === 'login'
                  ? 'Đăng nhập & Đồng bộ Sổ tiền'
                  : mode === 'register'
                    ? 'Tạo tài khoản bảo mật'
                    : 'Tạo phiên Khách mới'}
            </button>
          </form>
        </div>
      </div>
    </div>
  );
};
