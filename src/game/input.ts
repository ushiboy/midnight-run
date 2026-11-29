import { JoypadButton as Button } from '../../wasm/pkg/midnight_core.js';

export { Button };

const KEY_MAP: Record<string, number> = {
  ArrowUp: Button.Up,
  ArrowDown: Button.Down,
  ArrowLeft: Button.Left,
  ArrowRight: Button.Right,
  KeyW: Button.Up,
  KeyS: Button.Down,
  KeyA: Button.Left,
  KeyD: Button.Right,
  KeyX: Button.A,
  KeyZ: Button.B,
  Space: Button.A,
  ShiftLeft: Button.B,
  ShiftRight: Button.B,
  Enter: Button.Start,
};

/** Standard-mapping gamepad buttons → SNES buttons (by position, so B is the bottom face button). */
const PAD_MAP: Array<[number, number]> = [
  [0, Button.B],
  [1, Button.A],
  [2, Button.Y],
  [3, Button.X],
  [4, Button.L],
  [5, Button.R],
  [8, Button.Select],
  [9, Button.Start],
  [12, Button.Up],
  [13, Button.Down],
  [14, Button.Left],
  [15, Button.Right],
];

const STICK_DEADZONE = 0.5;

export interface ButtonSource {
  readonly bits: number;
}

export class InputController {
  private keyBits = 0;

  constructor(
    private readonly extra: ButtonSource[] = [],
    private readonly keysHeldElsewhere: () => boolean = () => false,
  ) {}

  private onKeyDown = (e: KeyboardEvent) => {
    if (this.keysHeldElsewhere()) return;
    const bit = KEY_MAP[e.code];
    if (bit === undefined) return;
    e.preventDefault();
    this.keyBits |= bit;
  };

  private onKeyUp = (e: KeyboardEvent) => {
    const bit = KEY_MAP[e.code];
    if (bit === undefined) return;
    e.preventDefault();
    this.keyBits &= ~bit;
  };

  private onBlur = () => {
    this.keyBits = 0;
  };

  attach(target: Window): () => void {
    target.addEventListener('keydown', this.onKeyDown);
    target.addEventListener('keyup', this.onKeyUp);
    target.addEventListener('blur', this.onBlur);
    return () => {
      target.removeEventListener('keydown', this.onKeyDown);
      target.removeEventListener('keyup', this.onKeyUp);
      target.removeEventListener('blur', this.onBlur);
    };
  }

  read(): number {
    let bits = this.keyBits | readGamepads();
    for (const source of this.extra) bits |= source.bits;
    return bits;
  }
}

function readGamepads(): number {
  let bits = 0;
  for (const pad of navigator.getGamepads?.() ?? []) {
    if (!pad) continue;
    for (const [index, bit] of PAD_MAP) {
      if (pad.buttons[index]?.pressed) bits |= bit;
    }
    const [x = 0, y = 0] = pad.axes;
    if (x < -STICK_DEADZONE) bits |= Button.Left;
    if (x > STICK_DEADZONE) bits |= Button.Right;
    if (y < -STICK_DEADZONE) bits |= Button.Up;
    if (y > STICK_DEADZONE) bits |= Button.Down;
  }
  return bits;
}
