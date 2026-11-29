export const LOCALES = ['ja', 'en'] as const;
export type Locale = (typeof LOCALES)[number];

export function pickLocale(language: string | undefined): Locale {
  return language?.toLowerCase().split('-')[0] === 'ja' ? 'ja' : 'en';
}

export function detectLocale(): Locale {
  return pickLocale(typeof navigator === 'undefined' ? undefined : navigator.language);
}
