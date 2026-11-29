import { type ReactNode, useEffect } from 'react';
import { IntlProvider } from 'use-intl';
import { detectLocale, type Locale } from './locale';
import en from './messages/en';
import ja from './messages/ja';

const MESSAGES = { ja, en } satisfies Record<Locale, typeof ja>;

declare module 'use-intl' {
  interface AppConfig {
    Locale: Locale;
    Messages: typeof ja;
  }
}

interface Props {
  locale?: Locale;
  children: ReactNode;
}

export function I18nProvider({ locale = detectLocale(), children }: Props) {
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  return (
    <IntlProvider locale={locale} messages={MESSAGES[locale]}>
      {children}
    </IntlProvider>
  );
}
