import type ja from '../i18n/messages/ja';

export const CONTROLS: Control[] = [
  { button: 'dpad', keys: { translated: 'arrowKeys' }, role: 'move' },
  { button: 'A', keys: { literal: 'X / Space' }, role: 'jump' },
  { button: 'B', keys: { literal: 'Z / Shift' }, role: 'breakfall' },
  { button: 'START', keys: { literal: 'Enter' }, role: 'start' },
];

export type PadButton = 'dpad' | 'A' | 'B' | 'START';

export type KeyHint = { translated: 'arrowKeys' } | { literal: string };

export interface Control {
  button: PadButton;
  keys: KeyHint;
  role: keyof typeof ja.controls.roles;
}
