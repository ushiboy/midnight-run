import type ja from './ja';

const en: typeof ja = {
  controls: {
    title: 'Controls',
    dpad: 'D-pad',
    arrowKeys: 'Arrow keys / WASD',
    roles: {
      move: 'Run (hold to speed up; a longer run-up jumps higher)',
      jump: 'Jump',
      breakfall: 'Breakfall (press just before landing)',
      start: 'Start / pause',
    },
    caution: 'A fall from higher than three times your height knocks you down.',
    note: 'Gamepads work too. On a smartphone, use the on-screen buttons.',
  },
  help: {
    open: 'Controls help',
    skip: "Don't show on start",
    close: 'Close',
  },
  install: {
    title: 'Install as an app',
    body: 'Opens full screen without the browser around it, and plays offline.',
    ios: 'To install it as an app, open the browser\'s Share menu and choose "Add to Home Screen".',
    action: 'Install',
    close: 'Close',
  },
  sound: {
    on: 'SOUND ON',
    off: 'SOUND OFF',
  },
  debug: {
    title: 'Debug',
    state: 'state',
    speed: 'speed',
    falling: 'falling',
    lastFall: 'last fall',
    breakfall: 'breakfall',
    ready: 'READY',
  },
};

export default en;
