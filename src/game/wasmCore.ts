import init, { GameHandle, type Sound, screen_height, screen_width, sound_cue_len } from '../../wasm/pkg/midnight_core';

export interface CoreStatus {
  state: string;
  vx: number;
  vy: number;
  dropFromApex: number;
  lastFall: number;
  lastLanding: string;
  x: number;
  y: number;
  canBreakfall: boolean;
}

export interface SoundCue {
  kind: Sound;
  /** How hard (0..1). */
  strength: number;
  /** Where on the screen, -1 (left) .. 1 (right). */
  pan: number;
  scaleStep: number;
}

export interface GameCore {
  readonly width: number;
  readonly height: number;
  step(buttons: number): void;
  render(): void;
  /** RGBA frame backed directly by wasm memory (no copy). */
  frame(): ImageData;
  status(): CoreStatus;
  takeSounds(): SoundCue[];
  /** The save to keep, once, after a stage is cleared in a new best time. */
  takeSave(): string | undefined;
  dispose(): void;
}

export async function loadGameCore(save: string | null): Promise<GameCore> {
  const wasm = await init();
  const handle = new GameHandle(save);
  const width = screen_width();
  const height = screen_height();
  const cueLen = sound_cue_len();
  let image: ImageData | null = null;
  let buffer: ArrayBuffer | null = null;

  return {
    width,
    height,
    step: (buttons) => handle.step(buttons),
    render: () => handle.render(),
    frame() {
      // Re-create the view if wasm memory grew (the old buffer is detached).
      if (!image || buffer !== wasm.memory.buffer) {
        buffer = wasm.memory.buffer as ArrayBuffer;
        const bytes = new Uint8ClampedArray(buffer, handle.frame_ptr(), width * height * 4);
        image = new ImageData(bytes, width, height);
      }
      return image;
    },
    status() {
      const s = handle.status();
      try {
        return {
          state: handle.state_label(),
          vx: s.vx,
          vy: s.vy,
          dropFromApex: s.dropFromApex,
          lastFall: s.lastFall,
          lastLanding: handle.landing_label(),
          x: s.x,
          y: s.y,
          canBreakfall: s.canBreakfall,
        };
      } finally {
        s.free();
      }
    },
    takeSounds() {
      const raw = handle.take_sounds();
      const cues: SoundCue[] = [];
      for (let i = 0; i + cueLen <= raw.length; i += cueLen) {
        cues.push({ kind: raw[i] as Sound, strength: raw[i + 1], pan: raw[i + 2], scaleStep: raw[i + 3] });
      }
      return cues;
    },
    takeSave: () => handle.takeSave(),
    dispose: () => handle.free(),
  };
}
