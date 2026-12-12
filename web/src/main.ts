import { bootstrapApplication } from '@angular/platform-browser';
import { provideZonelessChangeDetection } from '@angular/core';
import { provideRouter } from '@angular/router';
import { provideHttpClient } from '@angular/common/http';
import { provideServiceWorker } from '@angular/service-worker';
import { provideAnimations } from '@angular/platform-browser/animations';
import { App } from './app';
import { routes } from './app.routes';
import { LOCALE_STORAGE_KEY, isLocaleCode } from './i18n/locales';

// Set <html lang> before bootstrap so the first paint already carries the
// stored locale (the I18nService keeps it in sync afterwards).
try {
  const stored = localStorage.getItem(LOCALE_STORAGE_KEY);
  if (stored && isLocaleCode(stored)) {
    const tag: Record<string, string> = { pt: 'pt-BR', 'zh-Hans': 'zh-Hans' };
    document.documentElement.lang = tag[stored] ?? stored;
  }
} catch {
  /* private mode */
}

bootstrapApplication(App, {
  providers: [
    provideZonelessChangeDetection(),
    provideAnimations(),
    provideRouter(routes),
    provideHttpClient(),
    provideServiceWorker('ngsw-worker.js', { enabled: true }),
  ],
}).catch((err) => console.error(err));
