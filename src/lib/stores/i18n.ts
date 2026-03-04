import { register, init, getLocaleFromNavigator, addMessages, waitLocale, locale as $locale } from 'svelte-i18n';
import en from '@/lib/i18n/en.json';

const STORAGE_KEY = 'nodus.locale.v1';

export type SupportedLocale = 'en' | 'fr' | 'hi' | 'zh' | 'es' | 'ru' | 'de' | 'ja' | 'te' | 'ta';

export const SUPPORTED_LOCALES: SupportedLocale[] = [
  'en', 'fr', 'hi', 'zh', 'es', 'ru', 'de', 'ja', 'te', 'ta'
];

export const LOCALE_LABELS: Record<SupportedLocale, string> = {
  en: 'English',
  fr: 'Français',
  hi: 'हिन्दी',
  zh: '中文',
  es: 'Español',
  ru: 'Русский',
  de: 'Deutsch',
  ja: '日本語',
  te: 'తెలుగు',
  ta: 'தமிழ்'
};

function normalizeLocale(raw?: string | null): SupportedLocale {
  const base = String(raw || 'en').toLowerCase().split('-')[0] as SupportedLocale;
  return (SUPPORTED_LOCALES as string[]).includes(base) ? base : 'en';
}


register('en', () => import('../i18n/en.json'));
register('fr', () => import('../i18n/fr.json'));
register('hi', () => import('../i18n/hi.json'));
register('zh', () => import('../i18n/zh.json'));
register('es', () => import('../i18n/es.json'));
register('ru', () => import('../i18n/ru.json'));
register('de', () => import('../i18n/de.json'));
register('ja', () => import('../i18n/ja.json'));
register('te', () => import('../i18n/te.json'));
register('ta', () => import('../i18n/ta.json'));


export let i18nReady: Promise<void> = Promise.resolve();

export function setupI18n(): Promise<void> {
  const saved =
    (typeof localStorage !== 'undefined' && localStorage.getItem(STORAGE_KEY)) || null;

  const nav =
    (typeof window !== 'undefined' && getLocaleFromNavigator()) || null;

  const initial = normalizeLocale(saved || nav || 'en');

  addMessages('en', en);

  init({
    fallbackLocale: 'en',
    initialLocale: 'en',
  });

  
  i18nReady = waitLocale().catch(() => Promise.resolve());
  return i18nReady;
}

export function setLocaleSafe(lng: string) {
  const next = normalizeLocale(lng);
  $locale.set(next);
  try {
    localStorage.setItem(STORAGE_KEY, next);
  } catch {
    
  }
}
