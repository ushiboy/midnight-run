import { useEffect, useRef, useState } from 'react';
import { startFixedLoop } from '../game/gameLoop';
import { InputController } from '../game/input';
import { soundBoard } from '../game/sound';
import { readStored, STORAGE_KEYS, writeStored } from '../game/storage';
import { touchInput } from '../game/touch';
import { type CoreStatus, loadGameCore } from '../game/wasmCore';

const STATUS_INTERVAL_FRAMES = 6;

interface Props {
  onStatus?: (s: CoreStatus) => void;
  keysHeldByDialog?: boolean;
}

export function GameScreen({ onStatus, keysHeldByDialog = false }: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const onStatusRef = useRef(onStatus);
  onStatusRef.current = onStatus;
  const keysHeldByDialogRef = useRef(keysHeldByDialog);
  keysHeldByDialogRef.current = keysHeldByDialog;
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    let cleanup: (() => void) | undefined;

    loadGameCore(readStored(STORAGE_KEYS.save))
      .then((core) => {
        if (cancelled) return core.dispose();
        const canvas = canvasRef.current;
        if (!canvas) throw new Error('Canvas unavailable');
        canvas.width = core.width;
        canvas.height = core.height;
        const ctx = canvas.getContext('2d');
        if (!ctx) throw new Error('Canvas 2D context unavailable');
        const input = new InputController([touchInput], () => keysHeldByDialogRef.current);
        const detachPad = input.attach(window);
        const detachSound = soundBoard.attach(window);
        const detach = () => {
          detachPad();
          detachSound();
        };
        let frames = 0;
        const stop = startFixedLoop({
          step: () => {
            core.step(input.read());
            for (const s of core.takeSounds()) soundBoard.play(s.kind, s.strength, s.pan, s.scaleStep);
            const save = core.takeSave();
            if (save !== undefined) writeStored(STORAGE_KEYS.save, save);
          },
          draw: () => {
            core.render();
            ctx.putImageData(core.frame(), 0, 0);
            if (++frames % STATUS_INTERVAL_FRAMES === 0) onStatusRef.current?.(core.status());
          },
        });
        cleanup = () => {
          stop();
          detach();
          core.dispose();
        };
      })
      .catch((e: unknown) => setError(String(e)));

    return () => {
      cancelled = true;
      cleanup?.();
    };
  }, []);

  return (
    <div className="screen">
      <canvas ref={canvasRef} />
      {error && <div className="screen-error">{error}</div>}
    </div>
  );
}
