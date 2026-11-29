import { Button } from './input';

const DPAD_DEADZONE_RADIUS_RATIO = 0.2;
const DPAD_DIAGONAL_FROM_AXIS = Math.sin(Math.PI / 6);

type Hold = { dpad: HTMLElement } | { bit: number };
type Finger = { hold: Hold | null; bits: number };

export class TouchInput {
  bits = 0;
  private fingers = new Map<number, Finger>();
  private listeners = new Set<(bits: number) => void>();

  subscribe(fn: (bits: number) => void): () => void {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  private onDown = (e: PointerEvent) => {
    e.preventDefault();
    const finger = { hold: controlAt(e.clientX, e.clientY), bits: 0 };
    this.fingers.set(e.pointerId, finger);
    this.track(finger, e);
  };

  private onMove = (e: PointerEvent) => {
    const finger = this.fingers.get(e.pointerId);
    if (!finger) return;
    if (!keepsHold(finger.hold)) finger.hold = controlAt(e.clientX, e.clientY);
    this.track(finger, e);
  };

  private onUp = (e: PointerEvent) => {
    if (this.fingers.delete(e.pointerId)) this.update();
  };

  private track(finger: Finger, e: PointerEvent) {
    const hold = finger.hold;
    finger.bits = !hold ? 0 : 'dpad' in hold ? dpadBits(hold.dpad, e.clientX, e.clientY) : hold.bit;
    this.update();
  }

  private clear = () => {
    this.fingers.clear();
    this.update();
  };

  private update() {
    let bits = 0;
    for (const f of this.fingers.values()) bits |= f.bits;
    if (bits === this.bits) return;
    this.bits = bits;
    for (const fn of this.listeners) fn(bits);
  }

  attach(root: HTMLElement): () => void {
    const noMenu = (e: Event) => e.preventDefault();
    const onVisibility = () => document.hidden && this.clear();
    root.addEventListener('pointerdown', this.onDown);
    root.addEventListener('contextmenu', noMenu);
    window.addEventListener('pointermove', this.onMove);
    window.addEventListener('pointerup', this.onUp);
    window.addEventListener('pointercancel', this.onUp);
    window.addEventListener('blur', this.clear);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      root.removeEventListener('pointerdown', this.onDown);
      root.removeEventListener('contextmenu', noMenu);
      window.removeEventListener('pointermove', this.onMove);
      window.removeEventListener('pointerup', this.onUp);
      window.removeEventListener('pointercancel', this.onUp);
      window.removeEventListener('blur', this.clear);
      document.removeEventListener('visibilitychange', onVisibility);
      this.clear();
    };
  }
}

function controlAt(x: number, y: number): Hold | null {
  const el = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-pad], [data-bit]');
  if (!el) return null;
  if (el.dataset.pad === 'dpad') return { dpad: el };
  const bit = Number(el.dataset.bit);
  return Number.isFinite(bit) ? { bit } : null;
}

function dpadBits(dpad: HTMLElement, x: number, y: number): number {
  const rect = dpad.getBoundingClientRect();
  const r = rect.width / 2;
  const dx = x - (rect.left + r);
  const dy = y - (rect.top + rect.height / 2);
  const dist = Math.hypot(dx, dy);
  if (dist < r * DPAD_DEADZONE_RADIUS_RATIO) return 0;
  let bits = 0;
  if (Math.abs(dx) / dist > DPAD_DIAGONAL_FROM_AXIS) bits |= dx < 0 ? Button.Left : Button.Right;
  if (Math.abs(dy) / dist > DPAD_DIAGONAL_FROM_AXIS) bits |= dy < 0 ? Button.Up : Button.Down;
  return bits;
}

function keepsHold(hold: Hold | null): boolean {
  return hold !== null && 'dpad' in hold;
}

export const touchInput = new TouchInput();
