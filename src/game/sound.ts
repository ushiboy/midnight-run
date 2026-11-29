import { Sound } from '../../wasm/pkg/midnight_core.js';
import { SFX_KINDS, SNES_DSP_RATE, synth, VARIANTS } from './sfx';
import { readStored, writeStored } from './storage';

const MAJOR_SCALE = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21];
const BEEPS = new Set([Sound.Count, Sound.Go, Sound.Start]);
const MASTER_GAIN = 0.6;

const MUTE_KEY = 'midnight-run.muted';

/**
 * Plays the core's sound effects with Web Audio. Browsers only let a page
 * make sound after the player does something, so the audio starts on the
 * first key or touch (`attach`).
 */
export class SoundBoard {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  private banks = new Map<Sound, AudioBuffer[]>();
  private last = new Map<Sound, number>();
  muted = readStored(MUTE_KEY) === '1';

  attach(target: Window): () => void {
    const start = () => this.start();
    const events = ['keydown', 'pointerdown', 'touchstart'] as const;
    for (const e of events) target.addEventListener(e, start, { passive: true });
    return () => {
      for (const e of events) target.removeEventListener(e, start);
    };
  }

  private start() {
    if (this.ctx) {
      if (this.ctx.state === 'suspended') void this.ctx.resume();
      return;
    }
    const ctx = new AudioContext();
    this.ctx = ctx;
    this.master = ctx.createGain();
    this.master.gain.value = masterGain(this.muted);
    this.master.connect(ctx.destination);
    for (const kind of SFX_KINDS) {
      this.banks.set(
        kind,
        Array.from({ length: VARIANTS }, (_, i) => {
          const samples = synth(kind, i);
          const buf = ctx.createBuffer(1, samples.length, SNES_DSP_RATE);
          buf.copyToChannel(samples as Float32Array<ArrayBuffer>, 0);
          return buf;
        }),
      );
    }
  }

  setMuted(muted: boolean) {
    this.muted = muted;
    writeStored(MUTE_KEY, muted ? '1' : '0');
    if (this.master) this.master.gain.value = masterGain(muted);
  }

  /** Plays `kind` as hard as `strength` (0..1), placed `pan` (-1 left .. 1 right), `scaleStep` steps up the major scale. */
  play(kind: Sound, strength: number, pan: number, scaleStep: number) {
    const ctx = this.ctx;
    const bank = this.banks.get(kind);
    if (!ctx || !this.master || !bank || ctx.state !== 'running') return;
    const src = ctx.createBufferSource();
    src.buffer = bank[this.pickVariant(kind, bank.length)];
    const { rate, gain: level } = voice(kind, strength, scaleStep);
    src.playbackRate.value = rate;
    const gain = ctx.createGain();
    gain.gain.value = level;
    const panner = ctx.createStereoPanner();
    panner.pan.value = pan * 0.6;
    src.connect(gain).connect(panner).connect(this.master);
    src.start();
  }

  private pickVariant(kind: Sound, count: number): number {
    let i = Math.floor(Math.random() * count);
    if (i === this.last.get(kind)) i = (i + 1) % count;
    this.last.set(kind, i);
    return i;
  }
}

function masterGain(muted: boolean): number {
  return muted ? 0 : MASTER_GAIN;
}

function voice(kind: Sound, strength: number, scaleStep: number): { rate: number; gain: number } {
  if (kind === Sound.Flow) return { rate: 2 ** (MAJOR_SCALE[scaleStep] / 12), gain: 0.8 };
  const gain = 0.25 + 0.75 * strength;
  if (BEEPS.has(kind)) return { rate: 1, gain };
  const tone = kind === Sound.Step ? 0.94 + 0.14 * strength : 1.06 - 0.12 * strength;
  return { rate: tone * (0.96 + Math.random() * 0.08), gain };
}

export const soundBoard = new SoundBoard();
