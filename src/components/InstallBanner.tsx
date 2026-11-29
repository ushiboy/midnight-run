import { useId } from 'react';
import { createPortal } from 'react-dom';
import { useTranslations } from 'use-intl';
import type { InstallWay } from '../game/install';

interface Props {
  way: InstallWay;
  placement?: 'top' | 'bottom';
  onInstall: () => void;
  onClose: () => void;
}

export function InstallBanner({ way, placement = 'bottom', onInstall, onClose }: Props) {
  const t = useTranslations('install');
  const titleId = useId();
  return createPortal(
    <section className={`install-banner install-banner-${placement}`} aria-labelledby={titleId}>
      <img src={`${import.meta.env.BASE_URL}icon-192.png`} alt="" width={40} height={40} />
      <div className="install-banner-text">
        <h2 id={titleId}>{t('title')}</h2>
        <p>{way === 'ios' ? t('ios') : t('body')}</p>
      </div>
      <div className="install-banner-actions">
        {way === 'prompt' && (
          <button type="button" className="primary" onClick={onInstall}>
            {t('action')}
          </button>
        )}
        <button type="button" onClick={onClose}>
          {t('close')}
        </button>
      </div>
    </section>,
    document.body,
  );
}
