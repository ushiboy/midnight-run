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
  share: {
    title: 'Tell a friend',
    text: 'Midnight Run is a parkour action game in a city at night. If it opens inside an app like LINE, reopen it in Safari or Chrome and add it to your home screen to play it as an app, even offline.',
    sheet: 'Share',
    copy: 'Copy link',
    copied: 'Link copied',
    failed: "Couldn't share. Press and hold the address above to copy it",
    showQr: 'Show QR code',
    hideQr: 'Hide QR code',
    qrLabel: 'QR code for the Midnight Run address',
    qrNote: "Let your friend scan it with their phone's camera.",
    inAppNote:
      "Opened inside an app like LINE, it can't be installed. Tell your friend to reopen it in Safari or Chrome.",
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
