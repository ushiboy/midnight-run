export type ShareWay = 'sheet' | 'copy';
export type ShareOutcome = 'shared' | 'copied' | 'cancelled' | 'failed';

export interface ShareTarget {
  title: string;
  text: string;
  url: string;
}

type ShareNavigator = Navigator & {
  share?: (target: ShareTarget) => Promise<void>;
  canShare?: (target: ShareTarget) => boolean;
};

export function appUrl(doc: Document = document): string {
  const meta = doc.querySelector<HTMLMetaElement>('meta[property="og:url"]');
  if (!meta) throw new Error('Missing og:url');
  return new URL(meta.content, doc.baseURI).href;
}

export function shareWay(nav: Navigator = navigator): ShareWay | null {
  if (typeof (nav as ShareNavigator).share === 'function') return 'sheet';
  if (typeof nav.clipboard?.writeText === 'function') return 'copy';
  return null;
}

/**
 * Opens the OS share sheet, or copies the URL where there is none or the sheet fails.
 * Must be called directly from a user gesture, before any other `await`: Safari drops
 * the user activation that `navigator.share` and clipboard writes need after one.
 */
export async function shareApp(target: ShareTarget, nav: Navigator = navigator): Promise<ShareOutcome> {
  const browser = nav as ShareNavigator;
  if (shareWay(nav) === 'sheet' && browser.canShare?.(target) !== false) {
    try {
      await browser.share?.(target);
      return 'shared';
    } catch (error) {
      if (error instanceof DOMException && error.name === 'AbortError') return 'cancelled';
    }
  }
  if (typeof nav.clipboard?.writeText === 'function') {
    try {
      await nav.clipboard.writeText(target.url);
      return 'copied';
    } catch {}
  }
  return 'failed';
}

export function qrPath(modules: boolean[][]): string {
  return modules.flatMap((row, y) => row.flatMap((dark, x) => (dark ? [`M${x} ${y}h1v1h-1z`] : []))).join('');
}
