import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { I18nProvider } from '../i18n/I18nProvider';
import { ShareApp } from './ShareApp';

const STUBBED = ['share', 'clipboard'] as const;

describe('ShareApp', () => {
  const saved = new Map<string, PropertyDescriptor | undefined>();

  const stubNavigator = (values: Partial<Record<(typeof STUBBED)[number], unknown>>) => {
    for (const key of STUBBED) {
      Object.defineProperty(navigator, key, { configurable: true, value: values[key] });
    }
  };

  const renderShare = () =>
    render(
      <I18nProvider locale="en">
        <ShareApp />
      </I18nProvider>,
    );

  beforeEach(() => {
    document.head.innerHTML = '<meta property="og:url" content="https://example.com/game/">';
    for (const key of STUBBED) saved.set(key, Object.getOwnPropertyDescriptor(navigator, key));
    stubNavigator({});
  });

  afterEach(() => {
    cleanup();
    for (const key of STUBBED) {
      const descriptor = saved.get(key);
      if (descriptor) Object.defineProperty(navigator, key, descriptor);
      else Reflect.deleteProperty(navigator, key);
    }
  });

  it('shows the top page URL, browser note, and expandable QR', () => {
    renderShare();
    expect(screen.getByText('https://example.com/game/')).toBeTruthy();
    expect(screen.getByText(/reopen it in Safari or Chrome/)).toBeTruthy();
    expect(screen.queryByRole('img')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Show QR code' }));
    expect(screen.getByRole('img', { name: 'QR code for the Midnight Run address' })).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Hide QR code' }));
    expect(screen.queryByRole('img')).toBeNull();
  });

  it('labels the button by how the browser can pass the link on', () => {
    stubNavigator({ share: vi.fn() });
    const sheet = renderShare();
    expect(screen.getByRole('button', { name: 'Share' })).toBeTruthy();
    sheet.unmount();

    stubNavigator({ clipboard: { writeText: vi.fn() } });
    const copy = renderShare();
    expect(screen.getByRole('button', { name: 'Copy link' })).toBeTruthy();
    copy.unmount();

    stubNavigator({});
    renderShare();
    expect(screen.queryByRole('button', { name: 'Share' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Copy link' })).toBeNull();
  });

  it('hands the share sheet the title, message and top page URL', async () => {
    const share = vi.fn().mockResolvedValue(undefined);
    stubNavigator({ share });
    renderShare();
    const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Share' });
    fireEvent.click(button);
    expect(share).toHaveBeenCalledWith({
      title: 'Midnight Run',
      text: expect.stringContaining('Midnight Run is a parkour action game'),
      url: 'https://example.com/game/',
    });
    await waitFor(() => expect(button.disabled).toBe(false));
  });

  it('shows no status and enables the button again when the share sheet is cancelled', async () => {
    stubNavigator({ share: vi.fn().mockRejectedValue(new DOMException('Share canceled', 'AbortError')) });
    const { container } = renderShare();
    const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Share' });
    fireEvent.click(button);
    await waitFor(() => expect(button.disabled).toBe(false));
    expect(container.querySelector('[aria-live]')?.textContent).toBe('');
  });

  it('disables the button while the share sheet is open', async () => {
    let settle = () => {};
    stubNavigator({ share: vi.fn(() => new Promise<void>((resolve) => (settle = resolve))) });
    renderShare();
    const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Share' });
    fireEvent.click(button);
    expect(button.disabled).toBe(true);
    await act(async () => settle());
    expect(button.disabled).toBe(false);
  });

  it('reports that the link was copied', async () => {
    stubNavigator({ clipboard: { writeText: vi.fn().mockResolvedValue(undefined) } });
    renderShare();
    fireEvent.click(screen.getByRole('button', { name: 'Copy link' }));
    expect(await screen.findByText('Link copied')).toBeTruthy();
  });

  it('reports the failure when copying is refused', async () => {
    stubNavigator({ clipboard: { writeText: vi.fn().mockRejectedValue(new DOMException('', 'NotAllowedError')) } });
    renderShare();
    fireEvent.click(screen.getByRole('button', { name: 'Copy link' }));
    expect(await screen.findByText(/Couldn't share/)).toBeTruthy();
  });
});
