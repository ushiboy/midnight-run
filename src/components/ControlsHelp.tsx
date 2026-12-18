import { useEffect, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslations } from 'use-intl';
import type { InstallWay } from '../game/install';
import { CONTROLS } from './controls';
import type { Layout } from './layout';
import { ShareApp } from './ShareApp';

interface Props {
  layout: Layout;
  initialSkipOnStart?: boolean;
  install?: { way: InstallWay; onInstall: () => void };
  onClose: (skipOnStart: boolean) => void;
}

export function ControlsHelp({ layout, initialSkipOnStart = false, install, onClose }: Props) {
  const t = useTranslations();
  const [skip, setSkip] = useState(initialSkipOnStart);
  const titleId = useId();
  const closeRef = useRef<HTMLButtonElement>(null);
  const skipRef = useRef(skip);
  skipRef.current = skip;
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;

  useEffect(() => {
    closeRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onCloseRef.current(skipRef.current);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return createPortal(
    <div className="modal-backdrop">
      <div
        className={`modal${layout === 'desk' ? ' modal-keyboard' : ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId}>{t('controls.title')}</h2>
        <dl className="kv">
          {CONTROLS.map(({ button, keys, role }) => (
            <div key={button}>
              <dt>{button === 'dpad' ? t('controls.dpad') : button}</dt>
              <dd>
                {layout === 'desk' && (
                  <span className="keys">{'translated' in keys ? t(`controls.${keys.translated}`) : keys.literal}</span>
                )}
                {t(`controls.roles.${role}`)}
              </dd>
            </div>
          ))}
        </dl>
        <p className="caution">{t('controls.caution')}</p>
        <p className="note">{t('controls.note')}</p>
        {install?.way === 'ios' && <p className="note">{t('install.ios')}</p>}
        {install?.way === 'prompt' && (
          <button type="button" className="modal-install" onClick={install.onInstall}>
            {t('install.title')}
          </button>
        )}
        {layout === 'touch' && <ShareApp />}
        <div className="modal-actions">
          <label className="row">
            <input type="checkbox" checked={skip} onChange={(e) => setSkip(e.target.checked)} />
            {t('help.skip')}
          </label>
          <button ref={closeRef} type="button" onClick={() => onClose(skip)}>
            {t('help.close')}
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
