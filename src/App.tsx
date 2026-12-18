import { useRef, useState } from 'react';
import { useTranslations } from 'use-intl';
import { ControlsHelp } from './components/ControlsHelp';
import { GameScreen } from './components/GameScreen';
import { InstallBanner } from './components/InstallBanner';
import type { Layout } from './components/layout';
import { VirtualPad } from './components/VirtualPad';
import { skipHelpOnStart, skipInstallBanner } from './game/cookie';
import { useInstall } from './game/install';
import { soundBoard } from './game/sound';
import type { CoreStatus } from './game/wasmCore';

const layout: Layout = typeof matchMedia !== 'undefined' && matchMedia('(pointer: coarse)').matches ? 'touch' : 'desk';
const DEBUG = new URLSearchParams(window.location.search).get('debug') === 'true';

interface Props {
  debug?: boolean;
}

export function App({ debug = DEBUG }: Props) {
  const t = useTranslations();
  const [status, setStatus] = useState<CoreStatus | null>(null);
  const touchRoot = useRef<HTMLDivElement>(null);
  const [muted, setMuted] = useState(soundBoard.muted);
  const [help, setHelp] = useState(() => !skipHelpOnStart.isSet());
  const { way: installWay, install } = useInstall();
  const [bannerClosed, setBannerClosed] = useState(skipInstallBanner.isSet);
  const closeBanner = () => {
    skipInstallBanner.set();
    setBannerClosed(true);
  };
  const closeHelp = (skipOnStart: boolean) => {
    if (skipOnStart) skipHelpOnStart.set();
    else skipHelpOnStart.clear();
    setHelp(false);
  };
  const toggleSound = () => {
    soundBoard.setMuted(!muted);
    setMuted(!muted);
  };
  const soundLabel = muted ? t('sound.off') : t('sound.on');
  const showInstallBanner = installWay && !bannerClosed && !help;
  const dialogs = (
    <>
      {help && (
        <ControlsHelp
          layout={layout}
          initialSkipOnStart={skipHelpOnStart.isSet()}
          install={installWay ? { way: installWay, onInstall: install } : undefined}
          onClose={closeHelp}
        />
      )}
      {showInstallBanner && (
        <InstallBanner
          way={installWay}
          placement={layout === 'touch' ? 'top' : 'bottom'}
          onInstall={install}
          onClose={closeBanner}
        />
      )}
    </>
  );

  if (layout === 'touch') {
    return (
      <div className="touch-layout" ref={touchRoot}>
        <GameScreen keysHeldByDialog={help} />
        <VirtualPad root={touchRoot} onHelp={() => setHelp(true)} />
        <button type="button" className="pad-sound" aria-pressed={!muted} aria-label={soundLabel} onClick={toggleSound}>
          ♪ {muted ? 'OFF' : 'ON'}
        </button>
        {dialogs}
      </div>
    );
  }

  return (
    <main className="desk">
      <header className="bar">
        <h1>MIDNIGHT RUN</h1>
        <nav className="toolbar">
          <button type="button" aria-pressed={help} onClick={() => setHelp(!help)}>
            {t('help.open')}
          </button>
          <button type="button" className="sound-toggle" aria-pressed={!muted} onClick={toggleSound}>
            {soundLabel}
          </button>
        </nav>
      </header>
      <GameScreen onStatus={debug ? setStatus : undefined} keysHeldByDialog={help} />
      {debug && <DebugPanel status={status} />}
      {dialogs}
    </main>
  );
}

function DebugPanel({ status }: { status: CoreStatus | null }) {
  const t = useTranslations('debug');
  if (!status) return null;
  const f = (n: number) => n.toFixed(1);
  return (
    <section className="debug">
      <h2>{t('title')}</h2>
      <dl className="status">
        <dt>{t('state')}</dt>
        <dd>{status.state}</dd>
        <dt>{t('speed')}</dt>
        <dd>{f(Math.abs(status.vx))} px/f</dd>
        <dt>{t('falling')}</dt>
        <dd>{f(status.dropFromApex)} px</dd>
        <dt>{t('lastFall')}</dt>
        <dd>
          {f(status.lastFall)} px ({status.lastLanding})
        </dd>
        <dt>{t('breakfall')}</dt>
        <dd>{status.canBreakfall ? t('ready') : '—'}</dd>
      </dl>
    </section>
  );
}
