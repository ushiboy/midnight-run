import { describe, expect, it, vi } from 'vitest';
import { appUrl, qrPath, shareApp, shareWay } from './share';

describe('appUrl', () => {
  it('resolves the page URL without its query or hash', () => {
    const doc = document.implementation.createHTMLDocument();
    doc.head.innerHTML = '<meta property="og:url" content="/">';
    Object.defineProperty(doc, 'baseURI', { value: 'http://localhost:5173/?debug=true#x' });
    expect(appUrl(doc)).toBe('http://localhost:5173/');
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
        share: vi.fn().mockRejectedValue(Error()),
        clipboard: { writeText },
      } as unknown as Navigator),
    ).toBe('copied');
    expect(writeText).toHaveBeenCalledWith(target.url);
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
});
