import { mkdirSync, writeFileSync } from 'node:fs';
import { SFX_KINDS, SNES_DSP_RATE, synth, VARIANTS } from '../src/game/sfx.ts';
import { Sound } from '../wasm/pkg/midnight_core.js';

const dir = new URL('../wasm/target/sfx/', import.meta.url);

const STEP_RUN_GAP_S = 0.22;
const STEP_RUN_STEPS = 12;

function writeStepRun() {
  const gap = Math.round(SNES_DSP_RATE * STEP_RUN_GAP_S);
  const run = new Float32Array(gap * STEP_RUN_STEPS);
  for (let s = 0; s < STEP_RUN_STEPS; s++) run.set(synth(Sound.Step, s % VARIANTS).subarray(0, gap), s * gap);
  writeFileSync(new URL('step-run.wav', dir), wav(run));
}

function wav(samples: Float32Array): Buffer {
  const data = Buffer.alloc(samples.length * 2);
  for (const [i, v] of samples.entries()) data.writeInt16LE(Math.round(Math.max(-1, Math.min(1, v)) * 32767), i * 2);
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + data.length, 4);
  head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(SNES_DSP_RATE, 24);
  head.writeUInt32LE(SNES_DSP_RATE * 2, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write('data', 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
}

mkdirSync(dir, { recursive: true });

for (const kind of SFX_KINDS) {
  for (let i = 0; i < VARIANTS; i++)
    writeFileSync(new URL(`${Sound[kind].toLowerCase()}-${i}.wav`, dir), wav(synth(kind, i)));
  if (kind === Sound.Step) writeStepRun();
}
console.log(new URL('.', dir).pathname);
