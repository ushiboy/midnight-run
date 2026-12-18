import { encodeQR } from 'qr';
import { useMemo, useState } from 'react';
import { useTranslations } from 'use-intl';
import { appUrl, qrPath, type ShareOutcome, shareApp, shareWay } from '../game/share';

export function ShareApp() {
  const t = useTranslations('share');
  const url = appUrl();
  const way = shareWay();
  const [outcome, setOutcome] = useState<ShareOutcome | 'sharing' | null>(null);
  const [qrOpen, setQrOpen] = useState(false);
  const modules = useMemo(() => (qrOpen ? encodeQR(url, 'raw', { ecc: 'medium', border: 4 }) : null), [qrOpen, url]);
  const status = outcome === 'copied' ? t('copied') : outcome === 'failed' ? t('failed') : '';

  return (
    <section className="share-app">
      <h3>{t('title')}</h3>
      <p className="share-url">{url}</p>
      {way && (
        <>
          <button
            type="button"
            className="modal-install"
            disabled={outcome === 'sharing'}
            onClick={async () => {
              setOutcome('sharing');
              setOutcome(await shareApp({ title: 'Midnight Run', text: t('text'), url }));
            }}
          >
            {t(way)}
          </button>
          <p aria-live="polite">{status}</p>
        </>
      )}
      <button type="button" className="modal-install" onClick={() => setQrOpen(!qrOpen)}>
        {t(qrOpen ? 'hideQr' : 'showQr')}
      </button>
      {modules && (
        <div className="share-qr">
          <svg
            viewBox={`0 0 ${modules.length} ${modules.length}`}
            shapeRendering="crispEdges"
            role="img"
            aria-label={t('qrLabel')}
          >
            <rect width={modules.length} height={modules.length} fill="#fff" />
            <path d={qrPath(modules)} fill="#000" />
          </svg>
          <p>{t('qrNote')}</p>
        </div>
      )}
      <p className="note">{t('inAppNote')}</p>
    </section>
  );
}
