// 1:1 Web Audio API PCM synthesizer ported directly from macOS SoundManager.swift

export type SoundEffect = 'deal' | 'chip' | 'check' | 'fold' | 'win';

class CasinoSoundManager {
  private ctx: AudioContext | null = null;
  private buffers: Partial<Record<SoundEffect, AudioBuffer>> = {};

  private ensureContext(): AudioContext | null {
    if (typeof window === 'undefined') return null;
    if (!this.ctx) {
      const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      if (!AC) return null;
      this.ctx = new AC();
      this.buildBuffers(this.ctx);
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume();
    }
    return this.ctx;
  }

  private buildBuffers(ctx: AudioContext) {
    this.buffers.deal = this.makeToneBuffer(ctx, [620, 480], 0.055, 0.18);
    this.buffers.chip = this.makeToneBuffer(ctx, [1950, 2400], 0.065, 0.20);
    this.buffers.check = this.makeToneBuffer(ctx, [220, 170], 0.065, 0.24);
    this.buffers.fold = this.makeToneBuffer(ctx, [310, 190], 0.075, 0.16);
    this.buffers.win = this.makeChordBuffer(ctx, [523.25, 659.25, 783.99, 1046.5], 0.26, 0.20);
  }

  private makeToneBuffer(
    ctx: AudioContext,
    frequencies: number[],
    duration: number,
    volume: number
  ): AudioBuffer {
    const sr = 22050;
    const total = Math.floor(sr * duration);
    const buf = ctx.createBuffer(1, total, sr);
    const data = buf.getChannelData(0);
    const split = Math.max(1, Math.floor(total / Math.max(1, frequencies.length)));

    for (let i = 0; i < total; i++) {
      const idx = Math.min(frequencies.length - 1, Math.floor(i / split));
      const freq = frequencies[idx];
      const t = i / sr;
      const env = Math.exp(-t * 28.0);
      data[i] = Math.sin(2.0 * Math.PI * freq * t) * env * volume;
    }
    return buf;
  }

  private makeChordBuffer(
    ctx: AudioContext,
    frequencies: number[],
    duration: number,
    volume: number
  ): AudioBuffer {
    const sr = 22050;
    const total = Math.floor(sr * duration);
    const buf = ctx.createBuffer(1, total, sr);
    const data = buf.getChannelData(0);

    for (let i = 0; i < total; i++) {
      const t = i / sr;
      const env = Math.exp(-t * 8.5);
      let sum = 0;
      for (let idx = 0; idx < frequencies.length; idx++) {
        const offset = idx * 0.04;
        if (t >= offset) {
          sum += Math.sin(2.0 * Math.PI * frequencies[idx] * (t - offset));
        }
      }
      data[i] = (sum / frequencies.length) * env * volume;
    }
    return buf;
  }

  public play(effect: SoundEffect, enabled: boolean) {
    if (!enabled) return;
    const ctx = this.ensureContext();
    if (!ctx) return;
    const buf = this.buffers[effect];
    if (!buf) return;
    const src = ctx.createBufferSource();
    src.buffer = buf;
    src.connect(ctx.destination);
    src.start();
  }
}

export const soundManager = new CasinoSoundManager();
