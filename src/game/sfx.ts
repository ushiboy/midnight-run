import { Sound } from '../../wasm/pkg/midnight_core.js';

export const SNES_DSP_RATE = 32000;

export const SFX_KINDS = Object.values(Sound).filter((v): v is Sound => typeof v === 'number');

export const VARIANTS = 6;

const FREE_BAR_PARTIALS: Array<[ratio: number, amp: number, decayS: number]> = [
  [1, 1, 0.085],
  [2.756, 0.55, 0.05],
  [5.404, 0.3, 0.03],
  [8.933, 0.16, 0.02],
];

const B5_HZ = 987.8;
const FLOW_FIRST_NOTE_S = 0.06;

type Rand = () => number;

export function synth(kind: Sound, seed: number): Float32Array {
  const r = rng(kind * 7919 + seed * 104729 + 1);
  switch (kind) {
    case Sound.Step: {
      const out = new Float32Array(len(0.16));
      footfall(r, out, 0, 1, 1, 0.035);
      return normalize(out, 0.8);
    }
    case Sound.Jump: {
      const out = new Float32Array(len(0.2));
      footfall(r, out, 0, 0.7, 1.4, 0.06);
      return normalize(out, 0.8);
    }
    case Sound.Land: {
      const out = new Float32Array(len(0.28));
      footfall(r, out, 0, 1.4, 1.2, 0.07);
      footfall(r, out, len(0.012 + r() * 0.015), 1.1, 0.8, 0.06);
      mix(out, thump(len(0.2), 150, 85, 0.035), 0.35);
      mix(out, envelope(rbjBiquad(noise(len(0.2), r), 'bp', 320, 0.8), 0.002, 0.03), 0.6);
      return normalize(out, 0.9);
    }
    case Sound.LandHeavy: {
      const out = new Float32Array(len(0.45));
      footfall(r, out, 0, 1.6, 1.4, 0.1);
      footfall(r, out, len(0.01), 1.4, 1.0, 0.09);
      mix(out, thump(len(0.4), 140, 70, 0.06), 0.55);
      mix(out, envelope(rbjBiquad(noise(len(0.4), r), 'bp', 280, 0.8), 0.002, 0.06), 1.1);
      rustle(r, out, len(0.02), 0.18, 0.5);
      return normalize(out, 0.95);
    }
    case Sound.Roll: {
      const out = new Float32Array(len(0.6));
      rustle(r, out, 0, 0.42, 0.5);
      for (const [t, g] of [
        [0.02, 0.8],
        [0.16, 0.6],
        [0.34, 0.5],
      ]) {
        mix(out, thump(len(0.15), 150, 85, 0.025), 0.3 * g, len(t));
        mix(out, envelope(rbjBiquad(noise(len(0.15), r), 'bp', 380, 0.8), 0.002, 0.03), 0.9 * g, len(t));
      }
      footfall(r, out, len(0.44), 0.6, 0.8, 0.04);
      return normalize(out, 0.75);
    }
    case Sound.Skid: {
      const m = len(0.38);
      const rub = rbjBiquad(noise(m, r), 'bp', 2400, 0.9);
      const low = rbjBiquad(noise(m, r), 'bp', 700, 0.8);
      const grains = rbjBiquad(crackle(m, r, 0.12), 'bp', 3600, 1);
      const out = new Float32Array(m);
      for (let i = 0; i < m; i++) {
        const t = i / m;
        const shape = Math.min(1, t / 0.04) * (1 - t) ** 1.5;
        out[i] = (rub[i] * 0.5 + low[i] * 0.3 + grains[i] * 1.3) * shape;
      }
      return normalize(out, 0.7);
    }
    case Sound.Grab: {
      const out = new Float32Array(len(0.14));
      slap(r, out, 0, 1);
      slap(r, out, len(0.006 + r() * 0.012), 0.8);
      mix(out, envelope(rbjBiquad(crackle(len(0.08), r, 0.05), 'hp', 2800, 0.7), 0.001, 0.02), 0.7);
      return normalize(out, 0.75);
    }
    case Sound.Clang: {
      const out = new Float32Array(len(0.35));
      slap(r, out, 0, 0.9);
      ring(r, out, 0, 1.4);
      slap(r, out, len(0.008 + r() * 0.01), 0.6);
      return normalize(out, 0.7);
    }
    case Sound.Scrape: {
      const m = len(0.14);
      const rub = rbjBiquad(noise(m, r), 'bp', 1500 + r() * 500, 0.6);
      const low = rbjBiquad(noise(m, r), 'bp', 500, 0.8);
      const grains = rbjBiquad(crackle(m, r, 0.1), 'bp', 3000 + r() * 800, 1);
      const out = new Float32Array(m);
      for (let i = 0; i < m; i++) {
        const w = Math.sin((Math.PI * i) / m) ** 2;
        out[i] = (rub[i] * 0.6 + low[i] * 0.3 + grains[i] * 1.2) * w;
      }
      return normalize(out, 0.45);
    }
    case Sound.Whoosh: {
      const m = len(0.34);
      const src = noise(m, r);
      const peak = 0.4 + r() * 0.15;
      const out = sweepBandpass(src, (t) => 260 + 650 * Math.exp(-(((t - peak) / 0.22) ** 2)));
      let flutter = 0;
      for (let i = 0; i < m; i++) {
        const t = i / m;
        if (i % len(0.02) === 0) flutter = 0.75 + r() * 0.25;
        out[i] *= Math.exp(-(((t - peak) / 0.24) ** 2)) * flutter;
      }
      return normalize(out, 0.5);
    }
    case Sound.Count:
      return normalize(beep(880, 0.1, 0.08), 0.35);
    case Sound.Go:
      return normalize(beep(1760, 0.32, 0.25), 0.35);
    case Sound.Start: {
      const a = beep(1320, 0.035, 0.02);
      const b = beep(1760, 0.05, 0.07);
      const out = new Float32Array(a.length + b.length);
      out.set(a);
      out.set(b, a.length);
      return normalize(out, 0.3);
    }
    case Sound.Flow: {
      const pulse = (f: number, t: number) =>
        Math.sin(2 * Math.PI * f * t) + Math.sin(6 * Math.PI * f * t) / 4 + Math.sin(10 * Math.PI * f * t) / 9;
      const first = B5_HZ;
      const second = first * 2 ** (5 / 12);
      const cut = len(FLOW_FIRST_NOTE_S);
      const out = new Float32Array(cut + len(0.45));
      for (let i = 0; i < cut; i++) {
        const t = i / SNES_DSP_RATE;
        out[i] = pulse(first, t) * Math.min(1, t / 0.002) * Math.min(1, (FLOW_FIRST_NOTE_S - t) / 0.01);
      }
      for (let i = cut; i < out.length; i++) {
        const t = (i - cut) / SNES_DSP_RATE;
        out[i] = pulse(second, t) * Math.min(1, t / 0.002) * Math.exp(-t / 0.12);
      }
      return normalize(out, 0.32);
    }
    case Sound.Thud: {
      const out = new Float32Array(len(0.7));
      for (const [t, g] of [
        [0, 1],
        [0.11, 0.6],
      ]) {
        mix(out, thump(len(0.5), 120, 60, 0.09), 0.6 * g, len(t));
        mix(out, envelope(rbjBiquad(noise(len(0.5), r), 'bp', 240, 0.8), 0.002, 0.08), 1.4 * g, len(t));
      }
      rustle(r, out, len(0.01), 0.3, 0.6);
      footfall(r, out, 0, 0.5, 1.2, 0.12);
      return normalize(out, 1);
    }
  }
}

export function rng(seed: number): Rand {
  let s = seed >>> 0 || 1;
  return () => {
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return (s >>> 0) / 4294967296;
  };
}

function normalize(x: Float32Array, peak: number): Float32Array {
  let m = 0;
  for (const v of x) m = Math.max(m, Math.abs(v));
  if (m > 0) for (let i = 0; i < x.length; i++) x[i] *= peak / m;
  return x;
}

function footfall(r: Rand, out: Float32Array, at: number, weight: number, grit: number, scuffS: number) {
  const n = len(0.12);
  mix(out, thump(n, 190 + r() * 40, 110, 0.009), 0.18 * weight, at);
  mix(out, envelope(rbjBiquad(noise(n, r), 'bp', 450 + r() * 150, 0.9), 0.001, 0.01), 1.1 * weight, at);
  const m = len(scuffS * 3);
  const rub = rbjBiquad(noise(m, r), 'bp', 1800 + r() * 900, 0.8);
  const grains = rbjBiquad(crackle(m, r, 0.06), 'bp', 3200 + r() * 1200, 1.2);
  for (let i = 0; i < m; i++) rub[i] = rub[i] * 0.5 + grains[i] * 1.6;
  mix(out, envelope(rub, 0.002, scuffS), 1.0 * grit, at);
  const toe = at + len(0.025 + r() * 0.02);
  mix(out, envelope(rbjBiquad(noise(n, r), 'bp', 700, 0.8), 0.001, 0.007), 0.5 * weight, toe);
  mix(out, envelope(rbjBiquad(crackle(n, r, 0.08), 'hp', 2500, 0.7), 0.001, 0.02), 0.9 * grit, toe);
}

function thump(n: number, f0: number, f1: number, decay: number): Float32Array {
  const x = new Float32Array(n);
  let phase = 0;
  for (let i = 0; i < n; i++) {
    const f = f1 + (f0 - f1) * Math.exp(-i / (0.02 * SNES_DSP_RATE));
    phase += (2 * Math.PI * f) / SNES_DSP_RATE;
    x[i] = Math.sin(phase);
  }
  return envelope(x, 0.001, decay);
}

function rustle(r: Rand, out: Float32Array, at: number, dur: number, gain: number) {
  const m = len(dur);
  const x = rbjBiquad(noise(m, r), 'bp', 1200 + r() * 400, 0.6);
  const g = rbjBiquad(crackle(m, r, 0.03), 'bp', 2800, 1);
  for (let i = 0; i < m; i++) {
    const t = i / m;
    x[i] = (x[i] * 0.6 + g[i]) * Math.sin(Math.PI * t) ** 0.7;
  }
  mix(out, x, gain, at);
}

function crackle(n: number, r: Rand, clickChancePerSample: number): Float32Array {
  const x = new Float32Array(n);
  for (let i = 0; i < n; i++) if (r() < clickChancePerSample) x[i] = (r() * 2 - 1) * (0.3 + r());
  return x;
}

function slap(r: Rand, out: Float32Array, at: number, gain: number) {
  const n = len(0.06);
  mix(out, envelope(rbjBiquad(noise(n, r), 'bp', 1300 + r() * 600, 0.7), 0.0005, 0.006), 1.0 * gain, at);
  mix(out, envelope(rbjBiquad(noise(n, r), 'bp', 420 + r() * 120, 0.9), 0.001, 0.012), 0.8 * gain, at);
}

function noise(n: number, r: Rand): Float32Array {
  const x = new Float32Array(n);
  for (let i = 0; i < n; i++) x[i] = r() * 2 - 1;
  return x;
}

function ring(r: Rand, out: Float32Array, at: number, gain: number) {
  const f0 = 620 + r() * 120;
  const n = len(0.35);
  for (const [ratio, amp, decay] of FREE_BAR_PARTIALS) {
    for (const detune of [1, 1.0015 + r() * 0.0015]) {
      const f = f0 * ratio * detune;
      const x = new Float32Array(n);
      const ph = r() * Math.PI * 2;
      for (let i = 0; i < n; i++) x[i] = Math.sin(ph + (2 * Math.PI * f * i) / SNES_DSP_RATE);
      mix(out, envelope(x, 0.0005, decay), amp * gain * 0.5, at);
    }
  }
}

function envelope(x: Float32Array, attackS: number, decayS: number): Float32Array {
  const a = Math.max(1, len(attackS));
  for (let i = 0; i < x.length; i++) {
    x[i] *= i < a ? i / a : Math.exp(-(i - a) / (decayS * SNES_DSP_RATE));
  }
  return x;
}

function mix(out: Float32Array, src: Float32Array, gain: number, at = 0) {
  for (let i = 0; i < src.length && at + i < out.length; i++) out[at + i] += src[i] * gain;
}

function sweepBandpass(src: Float32Array, freqAt: (t: number) => number): Float32Array {
  const m = src.length;
  const out = new Float32Array(m);
  const block = len(0.01);
  for (let b = 0; b < m; b += block) {
    const seg = rbjBiquad(src.subarray(Math.max(0, b - block * 3), Math.min(m, b + block)), 'bp', freqAt(b / m), 0.7);
    out.set(seg.subarray(seg.length - Math.min(block, m - b)), b);
  }
  return out;
}

function rbjBiquad(x: Float32Array, type: 'lp' | 'bp' | 'hp', f: number, q: number): Float32Array {
  const w = (2 * Math.PI * Math.min(f, SNES_DSP_RATE * 0.45)) / SNES_DSP_RATE;
  const cos = Math.cos(w);
  const alpha = Math.sin(w) / (2 * q);
  let b0: number, b1: number, b2: number;
  if (type === 'lp') [b0, b1, b2] = [(1 - cos) / 2, 1 - cos, (1 - cos) / 2];
  else if (type === 'hp') [b0, b1, b2] = [(1 + cos) / 2, -(1 + cos), (1 + cos) / 2];
  else [b0, b1, b2] = [alpha, 0, -alpha];
  const [a0, a1, a2] = [1 + alpha, -2 * cos, 1 - alpha];
  const y = new Float32Array(x.length);
  let [x1, x2, y1, y2] = [0, 0, 0, 0];
  for (let i = 0; i < x.length; i++) {
    const v = (b0 * x[i] + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0;
    [x2, x1, y2, y1] = [x1, x[i], y1, v];
    y[i] = v;
  }
  return y;
}

function beep(freq: number, hold: number, fade: number): Float32Array {
  const n = len(hold + fade);
  const out = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / SNES_DSP_RATE;
    let v = 0;
    for (let h = 1; h * freq < SNES_DSP_RATE / 2 && h <= 9; h += 2) v += Math.sin(2 * Math.PI * freq * h * t) / h;
    const attack = Math.min(1, t / 0.003);
    const tail = t < hold ? 1 : Math.exp(-(t - hold) / (fade / 4));
    out[i] = v * attack * tail;
  }
  return out;
}

function len(sec: number): number {
  return Math.round(sec * SNES_DSP_RATE);
}
