export const SNES_NTSC_FRAME_HZ = 60.0988;
const MAX_CATCH_UP_STEPS = 4;

export interface LoopCallbacks {
  step(): void;
  draw(): void;
}

export function startFixedLoop({ step, draw }: LoopCallbacks): () => void {
  const stepMs = 1000 / SNES_NTSC_FRAME_HZ;
  let last = performance.now();
  let acc = 0;
  let handle = 0;

  const tick = (now: number) => {
    acc += now - last;
    last = now;
    let steps = 0;
    while (acc >= stepMs && steps < MAX_CATCH_UP_STEPS) {
      step();
      acc -= stepMs;
      steps++;
    }
    const fellTooFarBehind = steps === MAX_CATCH_UP_STEPS;
    if (fellTooFarBehind) acc = 0;
    if (steps > 0) draw();
    handle = requestAnimationFrame(tick);
  };

  handle = requestAnimationFrame(tick);
  return () => cancelAnimationFrame(handle);
}
