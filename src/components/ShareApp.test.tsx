import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { I18nProvider } from '../i18n/I18nProvider';
import { ShareApp } from './ShareApp';

describe('ShareApp', () => {
  beforeEach(() => {
    document.head.innerHTML = '<meta property="og:url" content="https://example.com/game/">';
    Object.defineProperty(navigator, 'share', { configurable: true, value: undefined });
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: undefined });
  });

  it('shows the top page URL, browser note, and expandable QR', () => {
    render(
      <I18nProvider locale="en">
        <ShareApp />
      </I18nProvider>,
    );
    expect(screen.getByText('https://example.com/game/')).toBeTruthy();
    expect(screen.getByText(/reopen it in Safari or Chrome/)).toBeTruthy();
    expect(screen.queryByRole('img')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Show QR code' }));
    expect(screen.getByRole('img', { name: 'QR code for the Midnight Run address' })).toBeTruthy();
  });
});
