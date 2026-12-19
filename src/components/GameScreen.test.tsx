import { cleanup, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { startFixedLoop } from '../game/gameLoop';
import { STORAGE_KEYS } from '../game/storage';
import { type GameCore, loadGameCore } from '../game/wasmCore';
import { GameScreen } from './GameScreen';

vi.mock('../game/wasmCore', () => ({ loadGameCore: vi.fn() }));
vi.mock('../game/gameLoop', () => ({ startFixedLoop: vi.fn(() => () => {}) }));

describe('GameScreen', () => {
  const fakeCore = (saves: (string | undefined)[]): GameCore => ({
    width: 256,
    height: 224,
    step: () => {},
    render: () => {},
    frame: () => new ImageData(1, 1),
    status: () => ({
      state: '',
      vx: 0,
      vy: 0,
      dropFromApex: 0,
      lastFall: 0,
      lastLanding: '',
      x: 0,
      y: 0,
      canBreakfall: false,
    }),
    takeSounds: () => [],
    takeSave: () => saves.shift(),
    dispose: () => {},
  });

  const startedLoop = async () => {
    await waitFor(() => expect(startFixedLoop).toHaveBeenCalled());
    return vi.mocked(startFixedLoop).mock.calls[0][0];
  };

  beforeEach(() => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue({
      putImageData: () => {},
    } as unknown as CanvasRenderingContext2D);
  });

  afterEach(() => {
    cleanup();
    localStorage.clear();
    vi.clearAllMocks();
    vi.restoreAllMocks();
  });

  it('starts the core with the save kept from an earlier visit', async () => {
    localStorage.setItem(STORAGE_KEYS.save, '{"version":1,"ghosts":[]}');
    vi.mocked(loadGameCore).mockResolvedValue(fakeCore([]));
    render(<GameScreen />);
    await startedLoop();
    expect(loadGameCore).toHaveBeenCalledWith('{"version":1,"ghosts":[]}');
  });

  it('starts the core with no save on a first visit', async () => {
    vi.mocked(loadGameCore).mockResolvedValue(fakeCore([]));
    render(<GameScreen />);
    await startedLoop();
    expect(loadGameCore).toHaveBeenCalledWith(null);
  });

  it('keeps the save the core hands over, and only then', async () => {
    vi.mocked(loadGameCore).mockResolvedValue(fakeCore([undefined, 'new best', undefined]));
    render(<GameScreen />);
    const loop = await startedLoop();
    loop.step();
    expect(localStorage.getItem(STORAGE_KEYS.save)).toBeNull();
    loop.step();
    expect(localStorage.getItem(STORAGE_KEYS.save)).toBe('new best');
    localStorage.setItem(STORAGE_KEYS.save, 'kept');
    loop.step();
    expect(localStorage.getItem(STORAGE_KEYS.save)).toBe('kept');
  });
});
