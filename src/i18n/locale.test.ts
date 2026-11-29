import { describe, expect, it } from 'vitest';
import { pickLocale } from './locale';

describe('pickLocale', () => {
  it('picks Japanese for any ja region', () => {
    expect(pickLocale('ja')).toBe('ja');
    expect(pickLocale('ja-JP')).toBe('ja');
  });

  it('falls back to English for other or unknown languages', () => {
    expect(pickLocale('fr-FR')).toBe('en');
    expect(pickLocale(undefined)).toBe('en');
  });
});
