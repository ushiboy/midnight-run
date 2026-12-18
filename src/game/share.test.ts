import { describe, expect, it, vi } from 'vitest';
import { appUrl, qrPath, shareApp, shareWay } from './share';

describe('appUrl', () => {
  const docWith = (ogUrl: string, baseURI: string) => {
    const doc = document.implementation.createHTMLDocument();
    doc.head.innerHTML = `<meta property="og:url" content="${ogUrl}">`;
    Object.defineProperty(doc, 'baseURI', { value: baseURI });
    return doc;
  };

  it('returns an absolute og:url as is', () => {
    expect(appUrl(docWith('https://example.com/midnight-run/', 'http://localhost:5173/'))).toBe(
      'https://example.com/midnight-run/',
    );
  });

  it('resolves the page URL without its query or hash', () => {
    expect(appUrl(docWith('/', 'http://localhost:5173/?debug=true#x'))).toBe('http://localhost:5173/');
  });
});

describe('sharing', () => {
  const target = { title: 'Midnight Run', text: 'Play Midnight Run', url: 'https://example.com/' };

  it('chooses the available sharing method', () => {
    expect(shareWay({ share: vi.fn() } as unknown as Navigator)).toBe('sheet');
    expect(shareWay({ clipboard: { writeText: vi.fn() } } as unknown as Navigator)).toBe('copy');
    expect(shareWay({} as Navigator)).toBeNull();
  });

  it('shares the target through the sheet', async () => {
    const share = vi.fn().mockResolvedValue(undefined);
    expect(await shareApp(target, { share } as unknown as Navigator)).toBe('shared');
    expect(share).toHaveBeenCalledWith(target);
  });

  it('does not copy when the share sheet is cancelled', async () => {
    const share = vi.fn().mockRejectedValue(new DOMException('', 'AbortError'));
    const writeText = vi.fn();
    expect(await shareApp(target, { share, clipboard: { writeText } } as unknown as Navigator)).toBe('cancelled');
    expect(writeText).not.toHaveBeenCalled();
  });

  it('copies when sharing fails', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    expect(
      await shareApp(target, {
        share: vi.fn().mockRejectedValue(new DOMException('', 'NotAllowedError')),
        clipboard: { writeText },
      } as unknown as Navigator),
    ).toBe('copied');
    expect(writeText).toHaveBeenCalledWith(target.url);
  });

  it('copies instead when the share sheet refuses the data', async () => {
    const share = vi.fn();
    const writeText = vi.fn().mockResolvedValue(undefined);
    expect(
      await shareApp(target, { share, canShare: () => false, clipboard: { writeText } } as unknown as Navigator),
    ).toBe('copied');
    expect(share).not.toHaveBeenCalled();
    expect(writeText).toHaveBeenCalledWith(target.url);
  });

  it('copies the URL when there is no share sheet', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    expect(await shareApp(target, { clipboard: { writeText } } as unknown as Navigator)).toBe('copied');
    expect(writeText).toHaveBeenCalledWith(target.url);
  });

  it('fails when copying is refused', async () => {
    const writeText = vi.fn().mockRejectedValue(new DOMException('', 'NotAllowedError'));
    expect(await shareApp(target, { clipboard: { writeText } } as unknown as Navigator)).toBe('failed');
  });

  it('fails when the browser can neither share nor copy', async () => {
    expect(await shareApp(target, {} as Navigator)).toBe('failed');
  });
});

describe('qrPath', () => {
  it('draws a square for each dark module', () => {
    expect(
      qrPath([
        [true, false],
        [false, true],
      ]),
    ).toBe('M0 0h1v1h-1zM1 1h1v1h-1z');
  });

  it('draws nothing for an all-light matrix', () => {
    expect(
      qrPath([
        [false, false],
        [false, false],
      ]),
    ).toBe('');
  });
});
